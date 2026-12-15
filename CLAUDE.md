# ZeroTag – working notes (formerly pixljszero; the local directory was renamed to `zerotag` on 2026-11-19, matching the git remote)

## Status 2026-12-15
- 1.0.5 = code-review release (REVIEW.md, all points treated). New: `rust/rustfmt.toml` (code is rustfmt-formatted: run `cargo fmt --all`),
  `.github/workflows/ci.yml` (fmt, clippy -D warnings, tests, `packaging/check-version.sh`, generated i18n table up to date),
  `zerotag-core::fsutil` (atomic writes), typed start errors (`nfc::FailKind`, `UpdateError`). Before pushing: fmt + clippy -D warnings + test.
  `build-rust-deb.sh` now uses `--locked` and needs Cargo.toml == app-builder.json == top CHANGELOG entry.

## Workspace `zerostack/` (since 2026-11-27)
- `~/Documents/githubsuko/zerostack/` groups the CardputerZero projects, each one an independent git repo (own remote, no merged history):
  `zerotag` (this one), `zerocart` (Rust, Cargo workspace `crates/`), `zerotier` (Rust, same layout, ex gbxflash), `zerostack-logos`
  (icon family sources: zerotag/zerocart/zerotier svg + make_*.py), `zeroptimize` (Rust app, github.com/sukoshi1507/zeroptimize, v0.1.1 published and installed on the device on 2026-11-28; the
  original script it is inspired by, xnohat/optimize-cardputer-zero, is kept git-ignored in its reference/ folder) and `CardputerZeroApps` (C++/CMake template + shared `.cache`). Goal: factor what they share
  (canvas/font/input/fb code copied from zerotag into zerocart/zerotier, build-deb script, publish procedure, icons) later.
- Sibling paths (`../zerocart`, `../CardputerZeroApps/.cache`) still hold because the projects stay neighbours. `legacy/.cache` is now a
  relative symlink (`../../CardputerZeroApps/.cache`). The CMake caches in `CardputerZeroApps/build/*` still contain the old absolute paths
  (regenerate them instead of editing).
- GOTCHA after moving a Rust project: tests that use `env!("CARGO_MANIFEST_DIR")` keep the OLD path in their binaries because cargo does not
  rebuild when no source changed (symptom: "cannot open .../githubsuko/zerotag/..." or catalogue tests failing). Fix: `touch` the crate
  roots (lib.rs/main.rs) or `cargo clean`. Done for zerotag, zerocart and zerotier on 2026-11-27, all tests green.
- Claude Code memory/sessions are keyed by the project path: start sessions from the new path.


Amiibo emulator for the M5Stack CardputerZero + Cap CC1101 (ST25R3916 NFC front end). Started from the
CardputerZero application template (MIT). Inspired by pixl.js (GPL-2.0) but **no pixl.js code is copied**:
the project stays MIT, written from the public format, amiitool (MIT) and M5Unit-NFC (MIT). Do not paste
GPL code from pixl.js (reading it for ideas was already done once; prefer public specs).

## Status 2026-11-24 (end of day) - READ THIS FIRST
- ZeroTag 1.0.0 is the RUST version and it is PUBLISHED: `main` = 5427ac6 (rust-port merged fast-forward), GitHub release v1.0.0 with
  ZeroTag_1.0.0_rev1_arm64.deb (14 MB, 954 amiibo thumbnails included by the user's decision: "free photos"), store PR
  CardputerZero/packages#785 merged automatically (CI passed). The Rust code is in `rust/` (3 crates: zerotag-core, zerotag-ui, zerotag-app);
  the old C++ app was MOVED to `legacy/` on 2026-11-24 (git mv: legacy/src, legacy/cmake, legacy/third_party, legacy/CMakeLists.txt,
  legacy/CMakePresets.json, legacy/vcpkg*.json, legacy/deploy.sh, legacy/THIRD_PARTY.md, legacy/tools/*.cpp). It still builds
  (`cd legacy && cmake --preset cp0-cross-clang && cmake --build build/cp0-cross-clang --config Release`, verified after the move: the
  binary has the same size as the released 0.5.0; `legacy/.cache` is a local symlink to ../CardputerZeroApps/.cache) but is unmaintained,
  CMake still says 0.5.0. Shared files stay at the root (assets/, config/, packaging/, screenshot/, app-builder.json, README, LICENSE);
  the legacy CMake reaches them through ZEROTAG_ROOT. NOTE: every path like `src/...`, `tools/*.cpp`, `cmake/...`, `third_party/...`,
  `build/...` in the older sections below means `legacy/<that path>`.
- Everything below this section that talks about LVGL/C++ describes the legacy app; the long "Rust port" section further down has the
  details and the lessons (fb refresh vs SPI bus, fontdue OOM, rotation delay, scan, manual...).
- Day-to-day: `cd rust && mise x rust@stable -- cargo test --release` (no rust on the host otherwise); package:
  `mise x rust@stable -- packaging/build-rust-deb.sh [--with-images]` (run from rust/ or anywhere; output dist/ZeroTag_<v>_rev1_arm64.deb;
  WITH images for the store, the user wants them in); publish a new version: bump `version` in rust/Cargo.toml AND app-builder.json, build the
  .deb with --with-images, merge to main + push, `gh release create vX.Y.Z <deb> --target main`, `gh repo sync sukoshi1507/packages`, then
  `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=url.https://github.com/.insteadOf GIT_CONFIG_VALUE_0=git@github.com: ~/AppBuilder/czdev publish --deb X.deb`
  from the repo root (updates of an existing package merge automatically within ~1 minute).
- Device (ask the user for the address): dpkg has zerotag 1.0.0-rev1 (the same .deb, minus the images in /usr/share: they live in
  ~/.zerotag/images on the device). Cleaned 2026-11-24: the C++ backup binary is gone, /tmp has nothing of ours, dpkg -V/--audit clean.
- Verified on hardware with the Rust version: Flipper Zero (full NTAG215 read), Nintendo Switch, 3DS and Wii U (the user: "tout fonctionne"),
  real scan of a Bokoblin, help, online update, manual+music, keyboard. iOS: dropped on purpose (user decision), do not chase it.
- i18n: the Rust strings now live in tools/i18n_strings.tsv (fr/en/ja/zh, independent of the C++ .def); `python3 tools/gen_i18n_rs.py` regenerates
  rust/zerotag-ui/src/i18n_strings.rs.
- Git hygiene: never put the device address in committed files (history of rust-port was rewritten once to remove it).
- Cleanup done 2026-11-24: branch rust-port deleted (local + GitHub, it was merged), the local backup branch and filter-branch's refs/original
  removed and the repo gc'd (no trace of the device address in any ref); stale build/, old C++ debs and dist staging removed; rust/target (1.5 GB)
  kept for fast rebuilds (`cargo clean` in rust/ frees it). Only `main` exists, tags v0.3.4 v0.4.0 v0.5.0 (C++) and v1.0.0 (Rust).

## State
- Template renamed to pixljszero, then to ZeroTag (ids `zerotag`); framebuffer found via /proc/fb (`fb_st7789v`), not /dev/fb0.
- `src/platform/st25r3916.*`: Cap power-on, SPI, init, NFC-A reader (REQA/WUPA, anticollision, select),
  Type 2 GET_VERSION / READ. Register map in `st25r3916_regs.h` (from M5Unit-NFC, MIT).
- `src/platform/st25r3916_emulation.cpp`: NFC-A NTAG215 emulation (state machine after M5Unit-NFC, Type 2
  commands in software). Test tool `tools/st25r3916_emulate.cpp` (`--blank` or a 540-byte image).
  With an iPhone (NFC Tools): select + READ 02 answered, but iOS then re-reads page 4 three times and
  closes the session; TX completes without errors. Cause open; next test with a Flipper Zero.
- `src/amiibo/`: load key_retail.bin, generate a signed blank NTAG215 from head/tail (random UID),
  verify signatures. `third_party/amiitool` is vendored (MIT).
- `assets/amiibo/amiibo_db.json` (954 entries) + `assets/amiibo/images/<id>.png` (thumbnails, committed on
  purpose: the user decided so). Rebuild with `tools/fetch_amiibo_db.py` / `tools/fetch_amiibo_images.py`.

## Verified on hardware
- IC identity 0x2A (type 0x28, rev 2); NFC-A tag detection with 7-byte UID; GET_VERSION = NTAG215;
  READ pages 0-131; a real amiibo read from a tag verified with the user's keys (format and keys are right).
- NFC-A emulation: a generated amiibo image (Zelda, Smash, from key_retail.bin) is read by amiitool on a
  Flipper Zero and recognised (name, series, UID). Blank tag with NDEF text also read by the Flipper.
  iPhone/NFC Tools selects the tag and reads pages 2 and 4, then re-reads page 4 and closes: iOS-specific,
  cause not proven. `tools/amiibo_gen.cpp` writes an image (host, links mbedtls 3.6.x + amiitool).
- Console acceptance: CLOSED 2026-11-22. The user verified a generated image on a Switch 2 (amiibo customised from it); 3DS/Wii U
  and the save write-back are considered fine by the user, no further test planned. Reference for emulation: M5Unit-NFC `emulation_layer_a_ST25R3916.cpp` (MIT).

## Hardware facts (CardputerZero, Debian 13 trixie aarch64, 352 MB RAM)
- The Cap is unpowered until GPIO26 (POWER_EN) is high AND /sys/class/leds/ext_5v_out/brightness = 1
  (otherwise every register reads 0x00). The driver does both and releases them on close().
- /dev/spidev0.2 only exists after loading the overlay (root): `dtoverlay spi0-spidev2-gpio22-overlay`
  (full name with `-overlay`). SPI mode 1, kernel CS on GPIO22. Lost at reboot.
- IRQ: rising edge, GPIO number unconfirmed (GPIO6 shows consumer "irq"). The driver polls registers.
- No hot-swap of Caps: power off the device before changing the Cap.
- libvlc is irrelevant here (video branch of the other repo was abandoned).
- The device user has passwordless sudo. Ask the user for the device address/SSH access each session.
  Ask before anything that changes the device; clean up /tmp files you create there.

## Keys and data
- `key_retail.bin` (160 bytes) sits at the repo root, git-ignored along with `*.bin`. Never commit it, never
  print it, never copy it elsewhere on my own initiative. Do not search for keys. Exception: the user asked
  (2026-11-19) for one copy on the device at ~/.zerotag/key_retail.bin (mode 600, dir 700), where the app reads it.
- Do not leave tag dumps lying around (shred them after use).

## Tools (build by hand, no CMake target yet)
- Device probe: cross-compile statically so the host libstdc++ does not matter:
  `aarch64-linux-gnu-g++ -std=c++17 -O2 -static -Isrc/platform tools/st25r3916_probe.cpp src/platform/st25r3916.cpp -o st25r_probe`
  then scp and run with sudo: `st25r_probe 30 [dump_file]` (polls 30 s, optional 540-byte dump).
- Host tests need mbedtls (not installed on the host; I built 3.6.2 from source in a scratch dir):
  `tools/amiibo_gen_test.cpp`, `tools/amiibo_verify.cpp` (link amiitool + libmbedcrypto).

## Open items
1. NFC-A emulation: DONE and verified (Flipper, Switch 2). Write-back of what a console writes: considered closed by the user.
2. DONE: mbedtls + `src/amiibo` + amiitool in CMake (`cmake/zerotag-amiibo.cmake`).
3. C++ loader (`amiibo_db`, `amiibo_library`) DONE and tested on the host. LVGL UI: DONE (src/app/zerotag_ui.*, Famicom
   look: 4 px red/cream pixel frame, NES cursor, gold triforce, dark only, Noto font, FR/EN/JA via F2). Designed (artboards at
   https://claude.ai/artifact/CZ2BdxdNsxvi2hyxUNEtrz, 6 screens, 320x170, dark palette), validated by the user.
   Needs more keys in `linux_input.cpp` (only ESC, arrows L/R, Z, C, 4-8 are mapped; the keyboard has all keys).
   Folders decided: backups in ~/amiibo, keys in ~/.zerotag/key_retail.bin, both configurable (the app runs
   as root under APPLaunch, so "~" must resolve to the user's home, not /root).
4. Cross build: DONE without Docker: `cmake --preset cp0-cross-clang` (host clang + the BSP sysroot's GCC 14
   headers, `-DCM0_USE_CLANG=ON` in cmake/toolchains/cp0-aarch64-linux-gnu.cmake), then
   `ninja -C build/cp0-cross-clang` (Release) gives `zerotag` (arm64). Built, linked and RUNNING on the device
   (0.5.0-rev1 installed 2026-11-22; Sym keys not individually checked, dropped on purpose). `.cache` is a symlink to ../CardputerZeroApps/.cache (shared deps, mbedtls is cloned there too).
5. DONE: no boot service any more (store policy). Real reboot tested 2026-11-22: /dev/spidev0.2 is gone after boot, and
   `sudo /usr/lib/zerotag/cap-setup` recreates it (root:spi 660); the app runs as the user (groups spi, gpio). NFC read after the
   reboot: verified too (probe read an NTAG215, identity 0x2A).
6. DONE: store metadata in app-builder.json (author, repo, descriptions, 6 screenshots, network permission true).
7. Optional: `ori.txt` is the user's note with the pixl.js URL; it is untracked.

## Published (2026-11-19)
- Public repo https://github.com/sukoshi1507/zerotag, release v0.3.0 with the .deb (no amiibo images inside).
- History was rewritten before publishing: author sukoshi1507 <17269210+sukoshi1507@users.noreply.github.com>,
  amiibo thumbnails removed (ignored, fetched with tools/fetch_amiibo_images.py; the app also reads ~/.zerotag/images).
- Local git config uses the noreply identity. Private builds with images: -DZEROTAG_BUNDLE_AMIIBO_IMAGES=ON.
- Not done: M5 store submission (app-builder.json still has share_code TODO, categories to confirm).

## Store submission (CardputerZero AppStore) - status 2026-11-19
- Process: `czdev publish --deb X.deb` (CardputerZero/AppBuilder) uploads the .deb to the author's GitHub release
  and opens a PR on CardputerZero/packages; first release needs a short video of the app on a real device in
  the PR comments. Policy script: raw.githubusercontent.com/CardputerZero/packages/main/.github/scripts/store_meta_policy.py
  (passes locally). No systemd system service may run as root: the package ships none; the SPI overlay is loaded
  with `sudo /usr/lib/zerotag/cap-setup` after each boot (like the existing store app amiibo-sim).
- Done: bin_name, categories, share_code ZTAG (free on 2026-11-19), 260 px icon in packaging/icon.png, locales.
- Left for the user: czdev login (GitHub device flow), more 320x170 screenshots (library/detail/emulation; they show
  thumbnails unless ~/.zerotag/images is moved away), the video, and the decision to open the PR.
- Not pushed yet: the 0.3.1 commit (public repo still at v0.3.0, which still has the root service).

## Keyboard and Cap setup (2026-11-19)
- CardputerZero keyboard (tca8418c, kernel driver with 3 layers: base, Sym, Fn; Shift is a normal modifier). The Sym
  symbols arrive as keypad/Japanese key codes wrapped in KEY_CD; official table:
  /usr/share/keymaps/tca8418_keypad_m5stack_keymap.map, implemented in src/platform/linux_input.cpp (verified on the
  device). Docs: https://cardputer.cc/docs/en/CP0_keys.md (keyboard overlay image: .../assets/docs/latest_key_sticker.png).
  APPLaunch keeps /dev/input/event3 open: other readers get no events, so probe keys from inside the app.
- UI screen CapSetup asks for the sudo password (src/platform/cap_setup.cpp: fork + `sudo -S`, no shell, wiped).
  Wrong-password path not tested (this account has passwordless sudo).
- Store PR #504 (v0.3.3) FAILED validation: postinst had `rm -f /etc/...` (CI pattern). Fixed in 0.3.4 (no maintainer script). Next: push + release v0.3.4, close #504, re-run czdev (needs GIT_CONFIG_* env to use HTTPS instead of git@github.com), re-post the video comment.


## Status 2026-11-22 - read this first
- Store: PR #505 (0.3.4) merged 2026-11-20; 0.4.0 published (release v0.4.0, PR CardputerZero/packages#563, merged). Updates now merge
  automatically. Publishing from here: fork sukoshi1507/packages must be in sync with upstream (`gh repo sync`, needs the `workflow`
  token scope: `gh auth refresh -h github.com -s workflow`, run it in the background so its device code stays valid), then
  `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=url.https://github.com/.insteadOf GIT_CONFIG_VALUE_0=git@github.com: ~/AppBuilder/czdev publish --deb X.deb`.
- 0.5.0 DONE, pushed and PUBLISHED: GitHub release v0.5.0, store PR CardputerZero/packages#672 merged automatically
  2026-11-22 18:05 UTC (CI passed, no manual review needed despite the network permission). Nothing pending on the store side.
- 0.5.0 content: optional online update (config `online`, Settings > Online;
  `src/platform/online_update.*` runs `curl` without a shell, saves ~/.zerotag/amiibo_online.json; `Database::merge` adds unknown
  figures flagged NEW, or SOON when the release date is in the future); search by hex id and accent-insensitive; new store
  screenshots (library, detail, emulation, search; the store allows 6 max). Verified on the device (curl present, download OK,
  setting persisted). The device runs the official 0.5.0-rev1 .deb (installed 2026-11-22 from the release, SHA matches the store CI);
  FR title "Chercher nouveautés" fits in Settings (screenshot checked). After the later reboot (APPLaunch update) the app
  opened the CapSetup screen by itself, the user typed the sudo password and /dev/spidev0.2 was recreated: the CapSetup right-password
  path is verified on the device, so the whole reboot flow works (app only, without running cap-setup by hand).
- DB completeness checked 2026-11-22: bundled 954 = AmiiboAPI 954 (lastUpdated 2026-11-13), no upcoming (future-dated) entries yet.
- Cross build tip: mbedtls-build in the shared .cache can hold stale symlinks that make cmake fail ("File exists"): delete
  ../CardputerZeroApps/.cache/cp0-deps/mbedtls-build and reconfigure. Release needs `cmake --build DIR --config Release`
  then `cpack -G DEB -C Release` (multi-config).
- Device screenshots: APPLaunch owns the keyboard, so the user navigates and I capture over ssh
  (`sudo ffmpeg -f fbdev -i /dev/fb0 -frames:v 1`). Device address: ask the user each session.

## Status 2026-11-19 (end of day) - older
- Everything is committed and pushed (origin/main = 7056a01). Public release v0.3.4 is the only one; the code in main is ahead of it.
- Store PR CardputerZero/packages#505 (v0.3.4): CI passed, video comments posted, OPEN with no maintainer reply as of 18:47 UTC.
  First release is merged by hand. Do NOT comment again or publish anything new until the maintainer answers.
  When it is merged: bump to 0.4.0 (CMakeLists.txt, app-builder.json, README), build the .deb, GitHub release v0.4.0,
  then `czdev publish --deb` (needs the HTTPS GIT_CONFIG_* trick, see above) - later updates merge automatically.
- Added after 0.3.4 (in main, installed on the device as 0.3.4-rev1 build from main):
  * Library: F2 favourite, F3 tabs All/Favourites/Recent (state in ~/.zerotag/library_state.txt), F4 scan a real amiibo
    (src/app/zerotag_ui.cpp scan_worker; the chip needs init_nfc_a() after open(), forgetting it left the chip as a dead reader).
  * Catalogue: F2 facets (amiibo series, game series, type; the DB has no platform field).
  * Sound (src/platform/audio.*): synthesised effects + chiptune played through `aplay` on a pipe; Settings > Sound (config key `sound`).
    TU-DU-TUUU after a successful scan.
  * Settings > Manual: 5-page demoscene screen (copper bars, sine scroller, starfield, music), FR/EN/JA.
  * Perf: main loop sleeps for real (lv_delay_ms busy-waited, 100% CPU); LV_USE_ASSERT_OBJ is off (it made each invalidation walk the tree).
    Idle ~0.3% CPU, manual screen ~34%.
- Untested (older list, see the 2026-11-22 status): wrong sudo password path (not observable on this account).
- Debug tips that worked: framebuffer screenshot over ssh (`ffmpeg -f fbdev -i /dev/fb0 -frames:v 1`), `strace -c -p`, `gdb -batch -p PID -ex "bt 8"`
  sampling, and a standalone probe (tools/st25r3916_probe.cpp) to separate hardware from app problems. Keep tag dumps off the disk.
- Build: scratch dir under the session scratchpad (cp0clang) keeps absolute paths to the old directory name: reconfigure it
  (`cmake --preset cp0-cross-clang -B <dir> -DFETCHCONTENT_SOURCE_DIR_MBEDTLS=../CardputerZeroApps/.cache/cp0-deps/mbedtls-src`) or use a fresh dir.

## Ideas not done yet (2026-11-22)
- iOS re-reads page 4 then closes the session (cause unproven); use the IRQ line instead of register polling.
- CTest targets for tools/*_test.cpp (host tests need only src/amiibo + a parse_id stub, see amiibo_db_test), CI for the cross build.
- Show the release date of an amiibo in the catalogue panel; check upcoming amiibo when AmiiboAPI lists future-dated ones (none on 2026-11-22).
- Wrong sudo password: cannot be observed on this account (sudoers NOPASSWD: ALL, sudo accepts any password; the code path
  PasswordRefused exists in cap_setup.cpp but needs an account without NOPASSWD). JA layout of the new screens checked by the user
  2026-11-22: OK.

## Rust port (branch `rust-port`, started 2026-11-24, local only, nothing pushed)
- Decided with the user: a Rust fork of the project in the same repo (workspace `rust/`), UI later with `embedded-graphics`
  on the framebuffer (`fb_st7789v`, 320x170) instead of LVGL. The C++ app stays the published version until the port has
  the same features. No GitHub repo created for it yet (ask first).
- Toolchain: no rustup/cargo on this host; use `mise x rust@stable -- cargo ...` (user space, rust 1.100). Run from `rust/`.
  aarch64 target not installed yet (`rustup target add` is not available through mise's plain install; check before cross build).
- DONE in `rust/zerotag-core`: `amiibo::{Keys, generate, rotate_uid, verify, parse_id}` (RustCrypto: aes, ctr, hmac, sha2; replaces
  mbedtls + vendored amiitool) and `amiibo::{Database, Entry, Facet}` (serde_json; load, merge online, accent-insensitive search, facets).
  11 unit tests (`cargo test`, synthetic keys, plus the bundled 954-entry catalogue).
- Crypto verified against the C++ build with the real key_retail.bin (read in place, never copied/printed): C++ gen -> Rust verify,
  Rust gen -> C++ verify, Rust rotate_uid -> C++ verify, all valid. The C++ tools were built in the scratchpad against
  /usr/lib/libmbedcrypto.so.3.6.7 and the headers in ../CardputerZeroApps/.cache/cp0-deps/mbedtls-src/include.
  Rust examples: `cargo build --release --examples` gives amiibo_gen / amiibo_verify / amiibo_rotate (same CLI as tools/).
- DONE 2026-11-24 (not yet run on the device): `nfc` module = ST25R3916 driver generic over a `Bus` trait (spidev + gpiocdev in
  `nfc/hw.rs`, mock bus in the tests), reader mode + Type 2, emulation state machine (`handle_type2` is a pure tested function).
  20 tests pass on the host. Examples `st25r_probe` / `st25r_emulate` (same CLI as tools/). Cross build:
  `cd rust && mise x rust@stable -- cargo build --release --target aarch64-unknown-linux-gnu --examples` (static, linker
  aarch64-linux-gnu-gcc in rust/.cargo/config.toml; the getaddrinfo/getpwuid linker warnings are harmless).
- Verified on the device 2026-11-24 (Rust, static aarch64 examples): identity 0x2A rev 2; probe on a real amiibo gives the same UID,
  GET_VERSION, pages and the same 540-byte dump as the C++ probe (cmp identical); `st25r_emulate --blank` read by a Flipper:
  field/selected detected, 414 reads served in 45 s. detect_tag rejects an all-zero UID (a spurious answer seen once with the
  amiibo not in place). Amiibo image (Link, generated by the Rust crate with the real keys, sent to /tmp
  and shredded after use): read by the Flipper and recognised by amiitool as Zelda, 548 reads served in 45 s: Rust signatures +
  Rust emulation validated end to end. Still to check: Switch, WRITE path, iOS. Test binaries removed from the device's /tmp
  (the SPI overlay stays loaded until the next reboot).
- Device (address: ask the user each session; login has groups spi/gpio): on 2026-11-24 only /dev/spidev0.1 existed (overlay not loaded: needs
  `sudo /usr/lib/zerotag/cap-setup`, asked the user before running it). Next step: scp the two aarch64 examples to /tmp, run
  cap-setup, probe a real tag, then emulate (Flipper/Switch) and compare with the C++ behaviour; clean /tmp afterwards.
- DONE 2026-11-24 (host tests, 37 pass): `amiibo::{LibraryState, Library, read_image, write_image}`, `config` (INI, save_setting keeps
  the rest of the file), `online_update` (curl via Command, `--ignored online` test downloads the real list), `cap_setup`
  (sudo -S via Command + os_pipe; the wrong-password path IS tested here with a fake `sh` helper), `nfc::EmulationSession`
  (worker thread, owns the Chip and gives it back in `finish`, autosave snapshot).
- DONE 2026-11-24: `input` (evdev key table incl. the Sym layer, checked against /usr/include/linux/input-event-codes.h in a test;
  non-blocking `Keypad` reader, keyboard detection through /sys/class/input/eventN/device/capabilities/key instead of an ioctl;
  `KeyRouter` = down / long press 700 ms / up). 44 host tests. NOT yet tried on the device (APPLaunch owns /dev/input/event3).
- DONE 2026-11-24: `audio` (same synthesis, aplay via Command; run on the device with `examples/audio_demo`: exits cleanly, no aplay
  left behind; whether it was audible is for the user to confirm), `device_status` (sysfs roots injectable, tested with fake trees),
  `screenshot` (PNG encoder for an RGBA buffer, ~/Pictures/Screenshots; the capture itself belongs to the UI layer). 54 host tests.
- Audio confirmed audible on the device by the user (2026-11-24, after checking PipeWire routing: default sink = ES8389 card).
- UI started 2026-11-24 in `rust/zerotag-ui` (software renderer, no toolkit): `Canvas` (0xRRGGBB, RGB565 export for the 640-byte-stride
  fb0 of the panel), `Fonts` (ab_glyph + memmap2 over the SAME system Noto Sans CJK Regular/Medium the C++ app uses, so the look matches; fontdue was tried
  first and got the process OOM-killed on the device (it parses all 65k outlines of the 19 MB .ttc; 352 MB RAM): never read these
  fonts whole. Measured on the device: load 115 ms, first draw 60 ms; the
  pixel-font idea is postponed, the Famicom feel comes from the frame/cursor/colours), `widgets::Painter` (frame, bar, footer, search
  field, list rows, scrollbar, star/triforce/cursor with the C++ coordinates) and `screens::catalogue`. Dev loop without the device:
  `cargo run --release -p zerotag-ui --example render_catalogue -- ../assets/amiibo/amiibo_db.json zelda_ fr out.png`, then compare with
  screenshot/*.png (the catalogue render is within ~1 px of the C++ one). Screens done (each rendered to PNG and compared with the C++ screenshots, ~1 px): catalogue, library, detail, emulation (AA rings),
  settings, facets; thumbnails (PNG decode + area-averaged scaling, cached, read from assets/amiibo/images or ~/.zerotag/images).
  Examples: render_catalogue, render_screens (library/detail/emulation/settings/facets). Not done yet: help, manual (demoscene), Cap
  setup, scan, the password field; framebuffer output (fb0 = panel-mipi-dbid, 320x170, RGB565, stride 640: `Canvas::to_rgb565`);
  the app loop (state machine, key handling, worker threads) that ties core + ui + input together. Font start-up cost is solved (see above).
- Simplified Chinese added (user request) to the Rust port only: `Lang::Zh` (code "zh"), strings in tools/i18n_zh_hans.tsv merged by
  tools/gen_i18n_rs.py into rust/zerotag-ui/src/i18n_strings.rs (regenerate with `python3 tools/gen_i18n_rs.py`; it fails when a string
  is missing or a placeholder differs). Font face 2 (SC) of the .ttc for zh, face 0 (JP) for fr/en/ja. The C++ app still has 3 languages.
- App (rust/zerotag-app, binary `zerotag`): main loop (Keypad -> KeyRouter -> App), `Framebuffer` (finds the 320x170 16 bpp fb under
  /sys/class/graphics; fb0 = panel-mipi-dbid), `Hardware` trait + `RealHardware`, App logic with 13 mock-hardware tests (cap setup right /
  wrong password, create blank, favourites/tabs, delete with double confirmation, emulation save-on-stop / autosave / worker death,
  settings persistence, facets, every screen x 4 languages). Options: `--assets DIR` (default /usr/share/zerotag, ./assets), `--png out.png
  --screen library|catalogue|settings|detail|capsetup` (headless render, used with HOME/ZEROTAG_AMIIBO_DIR/ZEROTAG_KEYS pointing to a scratch
  dir), `ZEROTAG_DEBUG=1` prints keyboard events. Bug found by the tests: a missing ~/amiibo made `create` fail (Library::new keeps the dir).
  Not ported yet in the app: help, manual, scan (F4 shows a banner), online update button; settings rows: language, rotation, sound,
  online toggle, cap, keys, folder.
- Device test 2026-11-24: the Rust UI draws correctly on fb0 with the user's 6 real backups (screenshot via ffmpeg fbdev). Launched over
  ssh no key reached it (3 keyboard devices opened but APPLaunch owns the keys) and the launcher's status icons draw over the top-right
  corner: to test the keyboard the app must be started BY APPLaunch (its .desktop runs /usr/bin/zerotag). Nothing was installed.
- !! Device state since 2026-11-24 (user agreed): /usr/bin/zerotag on the device is the RUST build (2875816 bytes); the published C++ 0.5.0
  binary is saved as /usr/bin/zerotag.cpp.bak (sha256 eab75d77fd12c9a70856f7a38fef6989b3b2c1e82a31b4508be4d6d7801dc726). Restore:
  `sudo install -m 755 /usr/bin/zerotag.cpp.bak /usr/bin/zerotag` (then remove the .bak). dpkg will see zerotag as modified until restored
  or reinstalled. Waiting for the user's feedback on keys / display / speed when launched from APPLaunch.
- Emulation finding 2026-11-24 (Flipper, built-in NFC Read): with the user's config (uid_rotation=yes) the Flipper said "unsupported tag" then
  "valid NTAG215, ID 0000". Cause: the Flipper reads in several short sessions (GET_VERSION/READ_SIG, field drops, pages...) and the original
  rule (also in the C++ app) rotated the UID at the FIRST field drop after a read, so the UID changed between the Flipper's sessions (the
  Switch reads in one go, which is why it never showed). Fixed in the Rust port: rotation now happens ROTATION_DELAY = 3 s after the reader
  left (cancelled if it comes back; also done when emulation is stopped with a rotation pending). Crypto is not the issue: rotate_uid takes
  ~130 us on the device. Also learnt: log lines written to ssh from the emulation thread delay the chip's answers (sessions shrink to <=7
  frames): never judge emulation with ZEROTAG_DEBUG logging on; use the counters (`--emulate FILE --seconds N` prints field/selected/reads
  from the main thread). The example tool st25r_emulate (no rotation) was read completely by the Flipper (~70 reads per session) on the
  real Young_Link backup. The C++ app (still on the device as .cpp.bak) has the old rotation rule; port the delay to C++ if it is kept.
  Careful: the emulation test runs rotated and autosaved the user's ~/amiibo/Young_Link_DDFA7E09.bin several times (new UID, still validly
  signed, same data): harmless but the file's UID is no longer the original one.
- ROOT CAUSE of the Flipper failures (found 2026-11-24, measured): the SCREEN REFRESH. The panel (fb0, panel-mipi-dbid) is on a SPI bus the
  Cap shares; a full 150 KB frame written at every counter change held the bus, the chip's answers came too late and the Flipper gave up:
  sessions of 4-5 reads instead of ~137 (a full NTAG215 read). The example tool (no display) and the C++ app (LVGL partial refresh, 250 ms
  tick) did not have the problem. Fixes in the Rust app: `Framebuffer::present` writes only the changed rows (`changed_row_runs`), and
  `App::can_flush` keeps the display quiet while a reader field is present or was seen < 600 ms ago (the frame is drawn once it left).
  After the fix: 137 reads per session on the device. Lesson: never push frames to the display during an emulation session.
  (The UID rotation change above was a real defect too but not the main one.)
  CONFIRMED by the user 2026-11-24: the Flipper reads the emulated Young Link with the Rust app launched from APPLaunch. Test binaries
  removed from the device's /tmp. Still unverified with the Rust app: Switch, the WRITE path, iOS, all the keyboard screens beyond what the
  user tried (they said "le reste fonctionne"). The device still runs the Rust build (C++ saved as /usr/bin/zerotag.cpp.bak).
- Scan of a real amiibo (F4) ported 2026-11-24: core `scan` module (`read_ntag215` over a `Type2` trait, tested with a fake tag; `ScanSession`
  thread that opens the Cap itself; `backup_stem`), UI `screens::scan`, app wiring (Hardware::start_scan/scan_snapshot/finish_scan/stop_scan,
  Cap-setup detour when the SPI device is missing, a finished scan stays on screen until ESC, second scan of the same figure gets a
  different file name via the UID suffix). Verified on the device: a real Bokoblin read in ~10 s (135 pages), recognised, saved. A blank
  NTAG215 (CC E1 10 3E 00, model id zeros) is correctly "hors catalogue". Test runs use ZEROTAG_AMIIBO_DIR=/tmp/zscan and `--screen scan`
  (prints `scan: ...` status lines); the dump was shredded. The device now runs the Rust build WITH the scan.
- Help (Fn+H, contextual lines per screen, toggles, ESC leaves, not on the password screen; Settings row "Aide") and the online update
  (Settings > "Chercher nouveautés": needs the Online toggle, curl thread with an injectable `Downloader`, reload + merge of the catalogue,
  banners UpdateDone/UpToDate/Failed, download cancelled when the app is dropped) ported 2026-11-24; settings rows are now
  language, rotation, sound, online, update, cap, keys, folder, help (the manual row is still missing). 23 app tests. `can_flush` now keeps
  the display quiet for ANY screen while an emulation runs (Help can be opened during one). Installed on the device; the real download and
  the keyboard use were left for the user to try.
- Manual (demoscene) ported 2026-11-24: `screens::manual` (copper bars, 14 stars at 3 speeds, 36-slot sine scroller, 5 pages; frame drawn
  last; every frame a pure function of page + elapsed time, helpers `bar_y`/`star_pos`/`scroll_offset` tested), app wiring (Settings row
  "Manuel", Left/Right pages with blip, music started/stopped in `go()`, redraw every 50 ms). Measured on the device: 2.3 % CPU and 7 MB RSS
  while the manual and its music run (the C++ app was ~34 %); no aplay left behind. The user confirmed the demo runs with its music.
  The Rust app now has every screen of the C++ one: library, catalogue, facets, detail, emulation, settings, help, manual, scan, cap setup.
- Debian package of the Rust build: `packaging/build-rust-deb.sh` (workspace version 0.6.0, `[profile.release]` lto + strip, 1.9 MB binary,
  .deb 784 KB: /usr/bin/zerotag, /etc/zerotag.conf (conffile), cap-setup, amiibo_db.json, APPLaunch .desktop + icons, README, copyright;
  no maintainer scripts, no thumbnails unless --with-images; Depends fonts-noto-cjk, Recommends curl alsa-utils sudo). Same package name
  `zerotag`, 0.6.0-rev1 > 0.5.0-rev1, so it upgrades the C++ one. NOT yet installed with dpkg on the device (the device still has the
  hand-copied binary + zerotag.cpp.bak); app-builder.json still says 0.5.0 and the store text is unchanged: a store release of the Rust
  version is the user's decision. Switch emulation verified by the user with the Rust build.
- 2026-11-24 DECISIONS by the user: the Rust version is the final one and becomes 1.0.0 (workspace + app-builder.json version 1.0.0, zh-CN store
  locale, store text mentions Simplified Chinese and the Rust rewrite); history of `rust-port` rewritten to drop the device address
  (filter-branch + force-with-lease, local backup branch backup/rust-port-before-rewrite, not pushed; old SHAs may linger on GitHub a while);
  ZeroTag_1.0.0_rev1_arm64.deb (800 KB) installed on the device with dpkg over 0.5.0-rev1 (dpkg -V clean; /usr/bin/zerotag.cpp.bak left in
  place, remove it once the user is happy). The upgrade deleted the thumbnails the old private 0.5.0 package shipped in
  /usr/share/zerotag/amiibo/images (the public package has none by design): restored by copying assets/amiibo/images to ~/.zerotag/images
  on the device (the app reads that folder). The C++ sources stay in the repo (CMake still says 0.5.0): decide later whether to move them to
  a `legacy/` folder. Store publication of 1.0.0 (GitHub release v1.0.0 with the .deb + `czdev publish`, see "Store submission") is NOT done yet.
- Next: the
  embedded-graphics UI (old line kept below for reference): library_state + config, platform (spidev/gpio ST25R3916 driver, emulation state machine, keyboard via evdev, audio,
  online_update, cap_setup), then the embedded-graphics UI. The NFC parts can only be checked on the device (ask for its address).
