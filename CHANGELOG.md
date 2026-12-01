# Changelog

Releases before 1.0.2 are described on the GitHub releases page.

## 1.0.2

- Fixes the app not starting on a stock Debian image: it asked for `NotoSansCJK-Medium.ttc`, which the `fonts-noto-cjk` package does not ship (only Regular and Bold), and quit at once with nothing on screen. The fonts now fall back from Medium to Bold to Regular, so any Noto Sans CJK file is enough.
