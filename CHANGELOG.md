# Changelog

All notable changes to this project will be documented in this file.

This project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

**English** · [简体中文](CHANGELOG.zh-CN.md)

## [0.1.0-alpha.23] - 2026-12-10

### Fixed
- fixed the config rows that never showed up: the row's draft was declared below the preview that watches it, so setup threw `Cannot access 'draft' before initialization` and the card rendered nothing below the group headers
- fixed the `--proxy` description taking the panel with it: vue-i18n reads a bare `@` as a linked message, and yt-dlp's own example URL is full of it — generated help text is now escaped, and a test refuses any message that cannot compile
- added the missing `fallbackWord` line, so the fallback modifier shows a word instead of its translation key

## [0.1.0-alpha.22] - 2026-12-09

### Added
- added the pieces a template is made of, under the four rows that take free syntax (`-o`, `-P`, `-S`, `--sub-langs`): 132 fields in nine categories, clicked into the cursor instead of typed by hand — `%(title)s`, `%(upload_date)s`, `%(playlist_index)02d`
- added a preview under those rows: yt-dlp runs the value against a sample video shipped with the app and prints the name it would really produce, so `%(title)s.%(ext)s` shows `示例视频标题 [dQw4w9WgXcQ].webm` rather than being taken on faith
- added the same preview for the format expression, the sort order and the subtitle filter: which streams `-S` picked, which languages `--sub-langs` matched
- added a reading for `-r`, `-R` and `--proxy`: `500K` is 512,000 bytes per second to yt-dlp, and `socks5h://127.0.0.1:1080` reads as `socks5h · 127.0.0.1:1080`
- added the three template modifiers as a note on the `-o` panel: truncation `.50s`, dating `>%Y-%m-%d`, fallback `|unknown` — with the warning that `>` yields NA on any field that is not a date

### Changed
- changed a misspelt field from a silently wrong filename into a red note under the row: unknown field names and missing type letters are named where they are typed
- changed the previews to be cached on disk in `Data/Cache/preview-cache.json`, keyed by yt-dlp version, so reopening the config page — or restarting the app — no longer re-runs yt-dlp for a value that has not changed

## [0.1.0-alpha.21] - 2026-12-09

### Added
- added `fps` to the format list, and to the card's video row: `1080p 1920×1080 · vp9 · 24 fps`
- added `Data/Cache` for the probe dump, swept at startup: a dump only outlives its fetch when the app was killed mid-read, and then nothing else would ever remove it

### Changed
- changed the plan card's grey labels from text into buttons: each one opens the config row it came from, already expanded, so "which row is this from" no longer costs a search through fifty flags
- changed those labels to say "temporary arguments" while the temporary box holds anything, because an override can move any row and naming a config key there would be a guess
- moved the network whitelist's aliases out of a hand-kept copy and into `ytdlpOptions.json`, so `-4` and `--user-agent` keep working even though neither is spelled `--force-ipv4` / `--add-headers`

### Fixed
- fixed a config with `--embed-subs` alone reporting "no subtitles": embedding downloads the subtitle files first, so the card now lists the languages it will fetch

## [0.1.0-alpha.20] - 2026-12-08

### Added
- added a "what this download will be" card above the download button: video, audio, subtitles, save path and extras, read from yt-dlp's own `-O` output on the fetched dump, so the format, container, subtitle languages and filename shown are the ones the download will really use
- added the warnings a *successful* fetch carries back, shown on the page instead of only in `Logs/yt-dlp`: an expired cookie file now says so where the user is looking, with "re-import" and "retry without cookies" beside it
- added a read-mode switch: `-J` full info (default) or `-f` with an expression, for checking what a selector picks without touching the config
- added a temporary-arguments box and an "ignore archive" checkbox, both scoped to the current URL; the archive switch adds `--no-download-archive --no-break-on-existing`, so a video already in the archive can be downloaded again without editing the config
- added a "change format" button to the card when the config's `-f` matches nothing: it reopens the box with that expression and re-reads, instead of sending the user to the config page

### Changed
- changed the fetch to take only the connectivity settings from the config (`--proxy`, `--add-headers`, `--force-ipv4`, `--socket-timeout`) plus the cookie: a download preference no longer decides whether fetching the info succeeds
- changed the fetch to pass `--ignore-config`, so a config the user keeps for their own `yt-dlp` runs cannot leak into what the GUI shows
- moved the cookie file name to its own line under the switches, so a long domain no longer pushes the "Cookies" button around
- split fetching into two steps: read the media with `-J`, then compute the plan offline with `--load-info-json`, so a refused `-f` costs a warning row instead of the whole page

### Fixed
- fixed fetch and download running under different configurations: a proxy set in the panel was ignored by "fetch info" while the download used it
- fixed an unmatchable `-f` failing the whole fetch; the media now loads, and the card names the expression that lost

## [0.1.0-alpha.19] - 2026-12-08

### Added
- added yt-dlp's own output to `Logs/yt-dlp/` for **fetch info**, under a `probe` task: a failed probe used to return its stderr to the page and throw it away, so the yt-dlp log stayed empty exactly when it was wanted
- added yt-dlp's last lines under the error on the new-download page, so a failed fetch explains itself without a trip to the log page

### Changed
- changed the probe to stop passing `--no-warnings`: a fetch that fails over cookies or signatures usually says so at warning level, and this is the only place that output surfaces

### Fixed
- fixed a failed "fetch info" being invisible in the app's own log as well; the URL and the yt-dlp invocation are now recorded
- stopped writing tao's two event-loop debug lines, which fire on every window focus and drowned the debug level

## [0.1.0-alpha.18] - 2026-12-08

### Changed
- changed each of the seven groups into its own card: bordered, spaced, and reduced to a single header line when shut, instead of a rule inside one long card
- changed the group headers to carry their "N set" and "N to fix" counts on the right edge, so a shut page reads as two columns of numbers
- raised the config page's type to the rest of the app's baseline: descriptions 11px to 13px, fields 12px to 13px, flag names 12px to 14px, group headers 40px to 44px; the two things one actually reads were two to three steps below every other page
- raised the log list from 11px to 12px, widening the time, level and source columns to match
- changed the seven rows the panel composes itself (content, max height, format expression, retry sleep, wait between downloads, SponsorBlock, categories) to the same three-line layout as an option row, with their note promoted to a normal description line; they were name / control / small print in three columns, a second layout sitting in the same list
- added a default/set badge and a reset button to those seven rows

### Fixed
- fixed jumping to a refused row from the new-download page landing on the group header, not the row, when the row belonged to the panel
- fixed the config page showing two "Config" titles; the config file path moved to the title line

## [0.1.0-alpha.17] - 2026-12-08

### Added
- added a description to every option row, taken from yt-dlp's own `--help` and generated into `src/shared/optionHelp.json` by `scripts/extract-option-help.py`; nothing about the fifty flags is hand-written prose any more
- added the three-line row layout: flag name with its short key, then the description at full width, then the field
- added a default/set badge per row and a reset button that clears the line, so "yt-dlp default" is a state the row can be returned to
- added yt-dlp's documented default as the placeholder when the help text names one (`-N`, `-R`, `--fragment-retries`, `--file-access-retries`, `--audio-quality`)
- added folding to the seven option groups; each header keeps its own counts of rows carrying a value and rows the rules refuse, so a shut group cannot hide a mistake, a group holding a refused value opens itself, and one Expand all / Collapse all switch sits on the page's title line
- added a log page built from the two log files: one merged timeline, a source segment (All / GUI / yt-dlp), level chips, a literal text filter, a day picker over the seven kept days, and follow-tail
- added a four-step GUI log level (error / warn / info / debug) that takes effect immediately, and a four-step yt-dlp level that is turned into the flags yt-dlp actually has (`-v`, `-q`, `-q --no-warnings`, with `--progress` added back so a quiet run still reports progress)

### Changed
- changed the config file to `Data/Config/yt-dlp.conf`; the flat `Data/yt-dlp.conf` is moved there once on first start
- changed `--user-agent` to the documented `--add-headers "User-Agent: …"`: the row stores the plain value, the file gets the whole header pair, and an old `--user-agent` line is still read and rewritten under the new name
- changed the panel's own hints to cover only what the help text does not — what an empty box means, what the panel composes from the rows above; the ones that merely repeated the help are gone
- changed the log page's data source from an in-memory buffer to the files themselves

### Removed
- removed the in-memory log buffer and the panel that showed it: two data sources drift apart, and the files already keep seven days
- removed the per-group **Advanced** disclosure, which would now be a fold inside a fold

## [0.1.0-alpha.16] - 2026-12-07

### Added
- added option validation: a value yt-dlp itself would refuse is stopped at the field, kept in the box with a sentence saying which shape is expected, and never written to the config
- added each row's long yt-dlp name beside its short key (`--concurrent-fragments` for `-N`), and the config now carries that long name too

- added the same rules to the Rust side: `config_write` now refuses a value the panel would have stopped, answers `E_OPTION_INVALID:<flag>:<rule>` and leaves the file untouched
- added a red count on the sidebar's Config entry and a gate on the download page that names how many settings need fixing and jumps straight to the first broken row
- added `src/shared/validateSamples.json`, one set of cases asserted by both `validate.samples.test.ts` and `option_validate.rs`, so the two implementations cannot drift
- added chips under the rows that have a handful of common spellings; a click fills the value, a second click on the same chip clears the row
- added a "What gets checked" section to the README, naming the rows that are judged and the three that are deliberately left alone
- moved the eight shape-only rules into `src/shared/validatePatterns.json`, compiled by both sides; the Rust copy of those patterns is gone

### Fixed
- fixed `--sponsorblock-mark` and `--sponsorblock-remove`, whose rule carried no category list of its own: every value was judged illegal, so neither row could be set at all
- fixed an output template being reported as a bad path, which put the path sentence under a template field

### Changed
- changed the panel's text and number fields to commit on blur or Enter instead of on every keystroke, so a half-typed rate or template no longer reaches the conf

## [0.1.0-alpha.15] - 2026-12-07

### Changed
- changed the window to drop the browser context menu: right-clicking outside a text field does nothing, while copy, cut and paste keep working inside one
- changed every browser accelerator key to do nothing: F5, Ctrl+R, Ctrl+P, Ctrl+F and F12 - Ctrl+R would reload the WebView, orphan the running downloads and leave the queue reporting them as interrupted

### Fixed
- fixed the `ffmpeg` yt-dlp spawns outliving the app when the window closes or the process is ended from Task Manager: each task now owns a job object holding its whole process tree, and closing the handle ends all of it; cancelling a task does the same
- fixed the release page body, which was written by hand in the workflow and had stopped at alpha.9: it now comes from the current section of `CHANGELOG.zh-CN.md`, and publishing aborts when that section is missing, still dated with a placeholder, or empty

## [0.1.0-alpha.14] - 2026-12-07

### Added
- added a sidebar shell: brand with the running version, a New download action, four task buckets, and the options and logs entries; the theme, language and tool-status controls moved from the header down to the sidebar footer
- added task buckets — All, In progress, Completed, Failed — whose counts always cover the whole list, so a number means "how much else is there" and does not shrink with the current filter
- added three bulk actions: start all (retries anything unfinished), cancel all, and clear completed; each greys out when it has nothing to act on
- added a task card with four lines — title and its actions, state pill with speed and remaining time, a progress bar, and percentage with transferred/total size — plus a state-coloured left edge
- added retry: an unfinished task keeps its URL, so retrying reuses the row instead of appending a duplicate; a failed card names yt-dlp's exit code
- added the version to the window, read from `tauri.conf.json` at runtime rather than from `package.json`, so the two cannot drift apart

### Changed
- new download is a page of its own instead of a section of one long scroll, and a started download jumps straight to the task list
- `interrupted` now counts as in progress and `cancelled` as failed: the first means the app closed mid-download, the second means "not finished, retry gets you there"
- pages are hidden with `v-show`, so log scroll position, folded option groups and the task list survive a page switch
- the header no longer carries the theme select or the language button; below 720px the sidebar collapses to a 48px icon rail

### Fixed
- filled in the missing release date for alpha.13

## [0.1.0-alpha.13] - 2026-12-06

### Changed
- `Data/` and `Logs/` now always sit in the same directory. The conf fell back to roaming while the logs fell back to local, so with an unwritable install folder the two ended up in different AppData trees for no user-visible reason; both use the local app data directory now, and a conf left in roaming is adopted once
- the nine single-letter options now lead with yt-dlp's long name and keep the short one as a suffix (`--paths  -P`); both were already in the manifest, only the display preferred the key
- split the option panel into seven sections — format & quality, download, subtitles, thumbnails & metadata, network, post-processing, advanced — because the old "output" group had grown to 16 rows and mixed file naming with subtitles
- section headings are now 12px bold with a divider between sections; at 11px muted they read like row labels rather than navigation
- the panel-order test no longer asserts the panel matches the manifest order, which grouping changes by design; it now asserts no key is shown twice

## [0.1.0-alpha.12] - 2026-12-??

### Changed
- replaced the cycling theme button with a select, so the current choice reads as a value instead of a label that changes under the click
- tightened every option row: a second `.control` rule in `OptionRow.vue` was centring each control and shrinking it to its content width, which is what left the middle column mostly empty

### Fixed
- fixed the install folder never being used: `PathResolver::executable_dir()` returns `Err` on a real install, so the probe was skipped and settings always went to the per-user folder. The executable's location now comes from `std::env::current_exe()` first
- added a one-time copy of settings left in the per-user folder to the portable folder once it turns out writable, so the move is not a silent reset

## [0.1.0-alpha.11] - 2026-12-06

### Added
- added the failing step and the tested folder to the "install folder is not writable" notice: `create-dir`, `write-probe` or `unknown-exe-dir`, with the OS error code when there is one
- added a downloads-folder button next to the log folder button
- added a theme switch with three states — `Theme: Auto` (follows the operating system), `Theme: Light`, `Theme: Dark` — saved across restarts and applied to the title bar too
- added task history that survives a restart, capped at 50 rows; a download that was still running when the window closed comes back as `interrupted`

### Changed
- added a one-sentence explanation under each option row; the flag name alone does not say what most of them do
- darkened the secondary text colour on the panel from 3.8:1 to 5.8:1, so the flag names clear the AA contrast threshold
- added ten panel rows: `--write-auto-subs`, `--convert-subs`, `--user-agent`, `--force-ipv4`, `--remote-components`, `--js-runtimes`, `--ignore-errors`, `--break-on-existing`, `--break-per-input`, `--continue`

### Fixed
- fixed the import dropping options that are merely aliases of managed ones: `--min-sleep-interval` (alias of `--sleep-interval`) and `--sub-lang` / `--srt-langs` (aliases of `--sub-langs`) now come across

## [0.1.0-alpha.10] - 2026-12-06

### Added
- added daily log files: `Logs/gui/` records app-side events, `Logs/yt-dlp/` keeps the tool's own output verbatim, one file per day each with seven days kept and older ones pruned at startup
- added a `Debug` switch to the log panel that takes effect on the running process at once, plus a shortcut that opens the log folder
- added the requested and the actually used format to each download's log
- added an `Open folder` button to finished downloads that opens the folder the file landed in
- added a dark palette that follows the operating system's setting
- added clipboard autofill: when the window regains focus and the URL field is empty, the link on the clipboard is offered

### Changed
- moved the cookie folder to `Data/Cookies`, with a one-time migration out of the old `<yt-dlp dir>/Cookies` that copies, reads back and compares before removing the old files
- set the option panel to 37 managed keys and removed the download page's format picker and save-folder box; the format now derives from `Content`, `Max height` and `Custom expression`
- made downloads run against the GUI's own config only by always passing `--ignore-config`
- made CI skip documentation-only pushes and pull requests; documentation-only changes no longer trigger CodeQL
- changed the licence from MIT to AGPL-3.0-only
- removed the `v0.1.0-alpha.1` … `alpha.9` tags along with their changelog entries; every one of them had been published under MIT

### Fixed
- fixed config file decoding to honour BOM, UTF-8 and GB18030 instead of UTF-8 only, and added a missing `# coding: utf-8` line when the file is rewritten
- fixed the list of config files to come from a simulate probe rather than a guess at the documented lookup order
- fixed yt-dlp output reading to continue past undecodable bytes instead of closing the pipe
