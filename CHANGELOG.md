# Changelog

## 1.0.4 (2026-12-03)

- Fixes closing the app while the help was shown over a running emulation: what the reader had written on the tag was
  not saved.

## 1.0.3 (2026-12-03)

- Esc: a short press on the library clears the filter, then quits. A long press no longer does anything in the app: it
  belongs to Gh0st OS.
- In the Gh0st OS sandbox, where `sudo` cannot give root, the Cap screen shows the command to type in the Terminal, and
  Enter looks again.
- Closing the app saves what the reader wrote on the emulated tag.
- Gh0st OS: closing the app (Esc held, SIGTERM) now takes its normal way out, in a few milliseconds.
- The app speaks the Gh0st OS shell link: it pauses cleanly behind other apps; an emulation goes on behind and with the screen dark.
- The screen and the keyboard are those the launcher names (`LV_LINUX_FBDEV_DEVICE`, `LV_LINUX_KEYBOARD_DEVICE`), with
  the previous detection as a fallback.
- A quiet app wakes 4 times a second instead of 50, and still answers a key at once.
- `.desktop` file: `X-Gh0st-Permissions=network` and `X-Gh0st-Background=true`.

## 1.0.2 (2026-12-01)

- Fixes the app not starting on a stock Debian image: it asked for `NotoSansCJK-Medium.ttc`, which the `fonts-noto-cjk` package does not ship (only Regular and Bold), and quit at once with nothing on screen. The fonts now fall back from Medium to Bold to Regular, so any Noto Sans CJK file is enough.

## 1.0.1 (2026-11-27)

- New ZeroStack family icon. No functional change from 1.0.0.

## 1.0.0 (2026-11-24)

Complete rewrite in Rust (the C++ sources stay in `legacy/` for reference). Same interface and features, lighter and faster.

- Same features: library of your backups, catalogue of 954 characters, blank signed amiibo, NTAG215 emulation (verified with a Flipper Zero and a Nintendo Switch 2), scan of real figures (F4), favourites and recent list, optional UID rotation, optional online catalogue update, in-app help (Fn+H) and the demoscene manual.
- New: Simplified Chinese (fr / en / ja / zh).
- Much lighter: about 2 % CPU and 7 MB of RAM while the manual and its music run (the C++ version used about 34 % CPU there). Statically linked: only `fonts-noto-cjk` is needed.
- Emulation fixes found on a real device: the screen shares the SPI bus with the Cap, so the display is only refreshed where it changed and not while a reader talks to the tag (readers like the Flipper read the whole tag in one session); the UID rotation waits 3 s after the reader left instead of changing at the first field drop.
- Amiibo thumbnails are included for display only; your `key_retail.bin` is not and is never needed in the package.

## 0.5.0 (2026-11-22)

- Optional online update of the catalogue (Settings > Online, off by default; downloads the public AmiiboAPI list, new figures marked NEW/SOON). The app stays fully offline unless the option is enabled.
- Search by id and without accents, new store screenshots.

## 0.4.0 (2026-11-20)

- Favourites and recent tabs, scan of a real amiibo (F4), catalogue facet filters.
- Sound effects and chiptune, demoscene manual screen, lower idle CPU.

## 0.3.4 (2026-11-19)

- Fix for the store validation: the package no longer ships any maintainer script (the `postinst` only cleaned the link of the boot service shipped in 0.3.0, and the store's CI rejects maintainer scripts).
- Amiibo thumbnails included for display, the Cap is enabled from the app with your sudo password, full keyboard mapping (Shift and Sym).
- If you installed 0.3.0 and want to clean up: `sudo systemctl disable zerotag-spi.service` (a harmless dangling link otherwise).

Earlier versions (0.3.0 to 0.3.3, C++) are not listed here.
