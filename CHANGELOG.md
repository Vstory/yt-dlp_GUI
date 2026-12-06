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
- made downloads run against the GUI's own config only by always passing `--ignore-config`, so a config kept for the user's own `yt-dlp` runs cannot leak into a GUI download
- made CI skip documentation-only pushes and pull requests; CodeQL no longer spends three language jobs on a typo in a README
- changed the licence from MIT to AGPL-3.0-only
- removed the `v0.1.0-alpha.1` … `alpha.9` tags along with their changelog entries; every one of them had been published under MIT

### Fixed
- fixed config file decoding to honour BOM, UTF-8 and GB18030 instead of UTF-8 only, and added a missing `# coding: utf-8` line when the file is rewritten
- fixed the list of config files to come from a simulate probe rather than a guess at the documented lookup order
- fixed yt-dlp output reading to continue past undecodable bytes instead of closing the pipe and failing the download with a broken-pipe error
