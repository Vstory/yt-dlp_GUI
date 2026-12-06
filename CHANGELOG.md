# Changelog
All notable changes to this project will be documented in this file.
This project adheres to [Semantic Versioning](http://semver.org/).

**English** · [简体中文](CHANGELOG.zh-CN.md)

## [0.1.0-alpha.10] - 2026-12-??

### Added
- added daily log files: `Logs/gui/` records what the app itself did, `Logs/yt-dlp/` keeps the tool's own output verbatim, one file per day each with seven days kept and older ones pruned at startup
- added a `Debug` switch to the log panel that takes effect on the running process at once, plus a shortcut that opens the log folder
- added the requested and the actually used format to every download's log, so a silent fallback to a worse quality is visible afterwards

### Changed
- moved the cookie folder to `Data/Cookies`, with a one-time migration out of the old `<yt-dlp dir>/Cookies` that copies, reads back and compares before removing the old files
- grew the option panel to 32 managed keys and removed the download page's format picker and save-folder box; the format now derives from `Content`, `Max height` and `Custom expression`
- made downloads run against the GUI's own config only by always passing `--ignore-config`
- made CI skip documentation-only pushes and pull requests; CodeQL no longer spends three language jobs on a typo in a README, so a config kept for the user's own `yt-dlp` runs cannot leak into a GUI download

### Fixed
- fixed config file decoding to honour BOM, UTF-8 and GB18030 instead of UTF-8 only, and added a missing `# coding: utf-8` line when the file is rewritten
- fixed the list of config files to come from a simulate probe rather than a guess at the documented lookup order
- fixed yt-dlp output reading to continue past undecodable bytes instead of closing the pipe and failing the download with a broken-pipe error

## [0.1.0-alpha.9] - 2026-12-06

### Added
- added a cancel button while editing an existing cookie file

### Changed
- reverted the lowercase cookie folder name from `0.1.0-alpha.8`

## [0.1.0-alpha.8] - 2026-12-06

### Changed
- changed the cookie folder name to lowercase

## [0.1.0-alpha.7] - 2026-12-06

### Changed
- changed config file discovery to ask yt-dlp itself through a simulate probe instead of guessing its lookup order
- changed the palette to Material 3 light
- replaced the CodeQL default setup with an advanced workflow that cancels superseded runs

## [0.1.0-alpha.6] - 2026-12-06

### Added
- added a view of the yt-dlp config actually in effect, a copy action for the log panel, and domain detection for cookie files

### Changed
- changed the palette to Material 3 dark

## [0.1.0-alpha.5] - 2026-12-06

### Added
- added an English and a Chinese UI to the NSIS installer

## [0.1.0-alpha.4] - 2026-12-06

### Added
- added a cookie manager with three import formats: Netscape, JSON and a raw header string

### Changed
- changed CI to keep the Rust cache on failure and to prefer offline pnpm installs

## [0.1.0-alpha.3] - 2026-12-06

### Added
- added a paste button, the JS runtime's name in the tool bar, and diagnostics on a failed probe

## [0.1.0-alpha.2] - 2026-12-06

### Added
- added Dependabot configuration

### Changed
- bumped dependencies
- pinned the runners to `windows-2025` and `ubuntu-26.04`

## [0.1.0-alpha.1] - 2026-12-06

### Added
- added the first working shell: Tauri 2 + Vue 3, tool detection for yt-dlp / ffmpeg / the JS runtime, the format list from `-J`, downloads as child processes with live progress, a task list and a log panel
