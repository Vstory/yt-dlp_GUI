# Changelog

**English** · [简体中文](CHANGELOG.zh-CN.md)

Dates are the day each version was tagged. Everything before `0.1.0-alpha.1` was unreleased work on
the initial skeleton.

## Unreleased

### Added

- **Daily log files.** `Logs/gui/` records what the app itself did; `Logs/yt-dlp/` keeps yt-dlp's own
  output verbatim. One file per day each, seven days kept, older ones pruned at startup.
- **A Debug switch in the log panel**, taking effect on the running process at once, plus a shortcut
  that opens the log folder.
- **Each download records the format it asked for and the format that actually ran**, so a silent
  fallback to a worse quality is visible afterwards.

### Changed

- **The cookie folder moved to `Data/Cookies`**, with a one-time migration out of the old
  `<yt-dlp dir>/Cookies` — copied, read back, compared, and only then removed from the old place.
- **The option panel grew to 32 managed keys**, and the download page lost its format picker and
  save-folder box; the format now derives from **Content**, **Max height** and **Custom expression**.
- **Downloads run against the GUI's own config only** — `--ignore-config` is always passed, so a
  config you keep for your own `yt-dlp` runs can never leak into a GUI download.

### Fixed

- **Config files are decoded as BOM / UTF-8 / GB18030** instead of UTF-8 only, and a missing
  `# coding: utf-8` line is added when the file is rewritten.
- **The config files yt-dlp actually loads are read from a simulate probe** rather than guessed from
  the documented lookup order.
- **Reading yt-dlp's output continues past undecodable bytes** instead of closing the pipe and
  failing the download with a broken-pipe error.

## [0.1.0-alpha.9](../../releases/tag/v0.1.0-alpha.9) — 2026-12-06

- A cancel button while editing an existing cookie file.
- Reverted the lowercase cookie folder name from `0.1.0-alpha.8`.

## [0.1.0-alpha.8](../../releases/tag/v0.1.0-alpha.8) — 2026-12-06

- The cookie folder name was lowercased.

## [0.1.0-alpha.7](../../releases/tag/v0.1.0-alpha.7) — 2026-12-06

- Config files are read from yt-dlp itself via a simulate probe, not guessed.
- Material 3 light palette.
- CodeQL defaults replaced by an advanced workflow that cancels superseded runs.

## [0.1.0-alpha.6](../../releases/tag/v0.1.0-alpha.6) — 2026-12-06

- Shows the yt-dlp config that is actually in effect, copies the log panel to the clipboard, and
  detects cookie file domains.
- Material 3 dark palette.

## [0.1.0-alpha.5](../../releases/tag/v0.1.0-alpha.5) — 2026-12-06

- The NSIS installer ships with an English and a Chinese UI.

## [0.1.0-alpha.4](../../releases/tag/v0.1.0-alpha.4) — 2026-12-06

- Cookie manager with three import formats: Netscape, JSON, and a raw header string.
- CI keeps the Rust cache on failure and prefers offline pnpm installs.

## [0.1.0-alpha.3](../../releases/tag/v0.1.0-alpha.3) — 2026-12-06

- Paste button, the JS runtime's name in the tool bar, and diagnostics on a failed probe.

## [0.1.0-alpha.2](../../releases/tag/v0.1.0-alpha.2) — 2026-12-06

- Dependency bumps and Dependabot configuration; runners pinned to `windows-2025` and `ubuntu-26.04`.

## [0.1.0-alpha.1](../../releases/tag/v0.1.0-alpha.1) — 2026-12-06

- First working shell: Tauri 2 + Vue 3, tool detection for yt-dlp / ffmpeg / JS runtime, the format
  list from `-J`, downloads as child processes with live progress, a task list, and a log panel.
