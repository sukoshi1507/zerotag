// SPDX-License-Identifier: MIT
//! ZeroTag for the CardputerZero (Rust port).
//!
//!   zerotag [--assets DIR] [--fb auto] [--png OUT.png] [--screen NAME] [--emulate FILE --seconds N] [--sandbox] [--help]
//!   NAME: library, catalogue, settings, detail, capsetup, scan, help, manual
//!
//! `--png` renders the first frame to a file and exits (no display, no keyboard): used to check the screens.

mod app;
mod fb;
mod gh0st;
mod hw;

use app::{App, Paths};
use std::path::PathBuf;
use std::time::Instant;
use zerotag_core::config::ApplicationConfig;
use zerotag_core::input::{KeyRouter, Keypad};
use zerotag_ui::{Canvas, SCREEN_H, SCREEN_W};

const USAGE: &str = "zerotag: amiibo emulator for the CardputerZero + Cap CC1101

  --assets DIR        folder with amiibo/amiibo_db.json (default /usr/share/zerotag, then ./assets; env ZEROTAG_ASSETS)
  --png OUT.png       render the first frame to a file and exit (no display, no keyboard)
  --screen NAME       start on a screen: library, catalogue, settings, detail, capsetup, scan, help, manual
  --emulate FILE      emulate the 540-byte image FILE without the UI (see --seconds)
  --seconds N         stop --emulate after N seconds (0: until interrupted)
  --sandbox           show the sandbox screens (also on when the process cannot gain privileges)
  -h, --help          this text";

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn find_assets(args: &[String]) -> PathBuf {
    if let Some(a) = arg_value(args, "--assets") {
        return PathBuf::from(a);
    }
    if let Some(a) = std::env::var_os("ZEROTAG_ASSETS") {
        return PathBuf::from(a);
    }
    for c in ["/usr/share/zerotag", "assets"] {
        if std::path::Path::new(c).join("amiibo/amiibo_db.json").exists() {
            return PathBuf::from(c);
        }
    }
    PathBuf::from("/usr/share/zerotag")
}

/// `$HOME` when set, else the home of the account running the process; never a shared folder such as /tmp.
fn home_dir() -> Option<PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    if let Some(h) = std::env::var_os("HOME").filter(|h| !h.is_empty()) {
        return Some(PathBuf::from(h));
    }
    let mut buf = vec![0u8; 4096];
    let mut pwd: libc::passwd = unsafe { std::mem::zeroed() };
    let mut out: *mut libc::passwd = std::ptr::null_mut();
    // SAFETY: `pwd`, `buf` and `out` outlive the call; getpwuid_r writes only inside them.
    let rc = unsafe { libc::getpwuid_r(libc::getuid(), &mut pwd, buf.as_mut_ptr().cast(), buf.len(), &mut out) };
    if rc != 0 || out.is_null() || pwd.pw_dir.is_null() {
        return None;
    }
    // SAFETY: pw_dir points to a NUL-terminated string inside `buf`.
    let dir = unsafe { std::ffi::CStr::from_ptr(pwd.pw_dir) }.to_bytes().to_vec();
    (!dir.is_empty()).then(|| PathBuf::from(std::ffi::OsString::from_vec(dir)))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return;
    }
    let Some(home) = home_dir() else {
        eprintln!("zerotag: cannot find the home directory (HOME is not set and the account has none)");
        std::process::exit(1);
    };
    let paths = Paths::for_home(&home, find_assets(&args));

    // The user's settings, else the packaged defaults (/etc/zerotag.conf).
    let mut config = ApplicationConfig::default();
    for file in [PathBuf::from("/etc/zerotag.conf"), paths.config.clone()] {
        let _ = config.load_into(&file);
    }

    let now = Instant::now();
    let mut app = match App::new(hw::RealHardware::default(), paths, &config, now) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("zerotag: {e}");
            std::process::exit(1);
        }
    };
    // `--sandbox`: shows the sandbox screens on a PC.
    app.sandboxed = args.iter().any(|a| a == "--sandbox") || zerotag_core::cap_setup::no_new_privs();
    app.debug_screen(arg_value(&args, "--screen").as_deref());
    let emulate = arg_value(&args, "--emulate");
    let max_seconds: u64 = arg_value(&args, "--seconds").and_then(|s| s.parse().ok()).unwrap_or(0);

    let mut canvas = Canvas::new(SCREEN_W, SCREEN_H, 0);
    if let Some(out) = arg_value(&args, "--png") {
        app.render(&mut canvas);
        let r = zerotag_core::screenshot::write_png(
            std::path::Path::new(&out),
            &canvas.to_rgba(),
            SCREEN_W as u32,
            SCREEN_H as u32,
        );
        if let Err(e) = r {
            eprintln!("zerotag: {e}");
            std::process::exit(1);
        }
        return;
    }

    let framebuffer = match fb::Framebuffer::open(SCREEN_W as usize, SCREEN_H as usize) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("zerotag: {e}");
            std::process::exit(1);
        }
    };
    let mut keypads = Keypad::discover();
    if keypads.is_empty() {
        eprintln!("zerotag: no keyboard found in /dev/input (the screen still works)");
    }
    let debug = std::env::var_os("ZEROTAG_DEBUG").is_some();
    if debug {
        eprintln!("zerotag: {} keyboard device(s)", keypads.len());
    }
    let mut router = KeyRouter::default();
    if let Some(f) = &emulate {
        app.debug_emulate(std::path::Path::new(f));
    }
    let started = Instant::now();
    let mut last_stats = None;
    let scan_test = arg_value(&args, "--screen").as_deref() == Some("scan");
    let mut last_scan_line = String::new();
    gh0st::catch_signals();
    let mut shell = gh0st::Shell::new(Instant::now());
    while !app.want_quit && !gh0st::quit_requested() && (max_seconds == 0 || started.elapsed().as_secs() < max_seconds)
    {
        let now = Instant::now();
        if shell.follow(now, &mut keypads, &mut router, Keypad::discover) == Some(gh0st::Change::Resume) {
            framebuffer.invalidate();
        }
        for kp in &mut keypads {
            for ev in kp.poll() {
                shell.touch(now);
                for r in router.on_event(ev, now) {
                    if debug {
                        eprintln!("zerotag: {r:?}");
                    }
                    app.on_routed(r);
                }
            }
        }
        if let Some(r) = router.tick(now) {
            app.on_routed(r);
        }
        app.tick(now);
        shell.link.awake(app.keeps_awake());
        if scan_test {
            let line = app.scan_status_line();
            if line != last_scan_line {
                eprintln!("scan: {line}");
                last_scan_line = line;
            }
        }
        if emulate.is_some() {
            let st = app.emulation_stats();
            if last_stats != Some(st) {
                eprintln!(
                    "field={} selected={} reads={} writes={}",
                    st.field as u8, st.selected as u8, st.reads, st.writes
                );
                last_stats = Some(st);
            }
        }
        if shell.frame(app.take_dirty(), now) {
            if !app.can_flush(now) {
                app.mark_dirty(); // a reader is talking to the tag: draw once it has gone
            } else {
                app.render(&mut canvas);
                if let Err(e) = framebuffer.present(&canvas) {
                    eprintln!("zerotag: framebuffer: {e}");
                }
                if std::mem::take(&mut app.want_screenshot) {
                    let shot =
                        zerotag_core::screenshot::save(&home, &canvas.to_rgba(), SCREEN_W as u32, SCREEN_H as u32);
                    app.screenshot_result(shot);
                }
            }
        }
        shell.sleep(keypads.iter().map(Keypad::fd), now);
    }
    app.shutdown();
}
