# yt-dlp GUI

**English** · [简体中文](README.zh-CN.md) · [Changelog](CHANGELOG.md)

A thin Windows desktop shell for [yt-dlp](https://github.com/yt-dlp/yt-dlp).

**Nothing is bundled.** The shell calls the `yt-dlp` on `PATH`.

## Requirements

Put these on `PATH`:

| Tool | Why |
|---|---|
| `yt-dlp` | the downloader itself (required) |
| `ffmpeg` | merging video+audio, audio extraction (required for most formats) |
| Deno or Node ≥ 22 | full YouTube support in yt-dlp ≥ 2025.11.12 (optional) |

The app only *detects* them and shows version badges. It does not download or update them.

Windows 10/11 x64. WebView2 Runtime is required (preinstalled on Win11; the installer pulls the bootstrapper on Win10).

## Install

Download the `.exe` from [Releases](../../releases). The build is not code-signed, so SmartScreen warns on first run.

## Interface

Four views behind a left sidebar. Switching keeps each view's state, so a download running under
**Tasks** keeps reporting while you edit options under **Config**.

| View | What it holds |
|---|---|
| **New download** | URL box, cookie toggle, the info card, then the download button |
| **Tasks** | every task, filtered into All / Running / Finished / Failed with live counts; retry, cancel and open-folder per row |
| **Config** | seven option groups, one card each and foldable — every row carries yt-dlp's own description, a default/set badge and a reset — plus import and the conf path |
| **Log** | one timeline merged from `Logs/gui` and `Logs/yt-dlp`, filtered by source, level and text |

The window carries no browser affordances: right-clicking shows no page menu outside text fields,
and F5 / Ctrl+R / Ctrl+P / Ctrl+F / F12 do nothing. Ctrl+R matters most — it would reload the
WebView, leave the running `yt-dlp` processes orphaned and make the queue report them as
interrupted.

## Options

There is no format picker and no save-to box on the download page; both live in **Options**. Each
row writes its own yt-dlp flag into `Data/Config/yt-dlp.conf` under the same name, and a line from that
file is a valid `yt-dlp` command-line argument as written.

| Group | What it holds |
|---|---|
| **Format** | what to download, audio format and quality, container, sorting, multistreams |
| **Download** | folder, filename template, overwriting, the download archive, resuming |
| **Subtitles** | writing, language selection, converting and embedding |
| **Metadata** | thumbnail, metadata, modification time, `.info.json` |
| **Network** | proxy, headers, connections, rate limit, retries, delays, timeouts |
| **Post-processing** | keeping the source video, SponsorBlock, chapters |
| **Extras** | JS runtimes, remote components, error handling, stopping rules |

Groups fold, and each header keeps its own two tallies — how many rows carry a value, how many hold
one the rules refuse — so a shut group cannot hide a mistake. A group holding a refused value opens
itself, and the badge on the sidebar counts the same rows.

### What each row writes

| Row | Flag |
|---|---|
| Download | `-f` — composed from **Content** + **Max height** + **Custom expression** |
| Only audio | `-x` |
| Audio format, Audio quality | `--audio-format`, `--audio-quality` |
| Merge container, Remux | `--merge-output-format`, `--remux-video` |
| Sort | `-S` |
| Multistreams | `--video-multistreams`, `--audio-multistreams` |
| Folder | `-P` |
| Filename | `-o` |
| Thumbnail | `--write-thumbnail`, `--embed-thumbnail`, `--convert-thumbnails` |
| Metadata | `--embed-metadata`, `--no-mtime`, `--write-info-json` |
| Subtitles | `--write-subs`, `--sub-langs`, `--embed-subs` |
| Keep original, No overwrite, Archive | `-k`, `--no-overwrites`, `--download-archive` |
| Proxy | `--proxy` |
| Connections | `-N` |
| Rate limit | `-r` |
| Retries | `-R`, `--fragment-retries`, `--file-access-retries` |
| Retry delay | `--retry-sleep` |
| Delay between requests | `--sleep-interval`, `--max-sleep-interval` |
| Throttled rate, Socket timeout | `--throttled-rate`, `--socket-timeout` |
| SponsorBlock | `--sponsorblock-remove`, `--sponsorblock-mark` |
| Chapters | `--embed-chapters` |

`-f` is the only flag built from more than one control: **Content** and **Max height** compose an
expression, and a non-empty **Custom expression** takes over while those two grey out.

### What gets checked

A value is refused twice: when the field is left, and again in Rust before the line is written. The
second pass exists for what never goes through the first — a conf from an older build, a hand edit,
an import. It answers `E_OPTION_INVALID:<flag>:<rule>` and leaves the file untouched.

Rows whose values have a handful of common spellings carry chips underneath; clicking one fills it,
clicking the one already set clears the row.

| Judged as | Rows | Why |
|---|---|---|
| free text | `-f`, `-S`, `--user-agent` | a format selector or a user agent cannot be covered by a rule |
| a closed set | `--audio-format`, `--merge-output-format`, `--remux-video`, `--convert-thumbnails`, `--convert-subs`, `--sponsorblock-remove`, `--sponsorblock-mark` | yt-dlp accepts a fixed list, `aac>m4a/mkv` and `all,-filler` included |
| a count, sometimes bounded | `-N`, `-R`, `--fragment-retries`, `--file-access-retries`, `--sleep-interval`, `--max-sleep-interval`, `--socket-timeout` | a wrong shape is a failed run, not a preference |
| a syntax that does not look like one | `--audio-quality`, `-r`, `--throttled-rate`, `--retry-sleep`, `--proxy`, `--sub-langs`, `--js-runtimes`, `--remote-components` | `128K`, `exp=1:20` and `en.*` are all legal |
| a path or a template | `-P`, `-o`, `--download-archive` | Windows refuses `< > : " \| ? *`; the drive letter is the one legal colon |

Three holes, each bought with a rejection we did not want. `-f` and `-S` are never judged, because a
format expression cannot be covered by a rule and guessing wrong would refuse a value that works. On
Linux and macOS a path is only refused for a NUL byte — `:` and `?` are ordinary characters there, and
`-P /home/me/Downloads:1` has to stay legal. `--user-agent` is never judged at all.

## Development

```sh
pnpm install
pnpm dev          # Vite dev server (frontend only, no Tauri window)
pnpm build        # type-check + bundle
pnpm check:locales
```

All Rust compilation, `cargo check` and `cargo test` happen in CI (`.github/workflows/build.yml`) — no local Rust toolchain is required, by design. `src-tauri/Cargo.lock` is generated by that job and committed back; do not hand-edit it.

## Status

| Stage | What | State |
|---|---|---|
| P0 | Skeleton, build, CI | done |
| P1 | `tools_status` + `probe`, format picker | done |
| P2 | `start_download`, progress events, task list, log panel | done |
| P3 | open folder, error-code mapping, cancel edge cases | done |
| P4 | full i18n, themes, window state | done |
| P5 | first release (NSIS) | alpha series, in progress |

P2 shipped in four batches:

- Download path: `start_download`, progress events, task list, log panel.
- Cookie manager: Netscape/JSON/header import, the folder later moved into `Data/Cookies`.
- Config and options: GUI-owned `Data/Config/yt-dlp.conf`, one-way import; 37 managed keys; the download page has no format picker or save box.
- Daily logs: `Logs/gui` and `Logs/yt-dlp`, one file per day with seven kept.

## Design

- Tauri 2 + Vue 3 + TypeScript + Rust, WebView2 as the renderer; the NSIS installer stays in the single-digit MB range.
- `src/locales/en.json` is the single source of truth for UI strings; other locales must carry the same key set (`pnpm check:locales` enforces it).
- Download progress is parsed only from yt-dlp's `%(progress)j` JSON lines and video info only from `-J`; human-readable output is never parsed.
- The Rust side returns stable error codes, never sentences — all copy lives in the locale files.
- The GUI owns its yt-dlp settings, which live in `Data/Config/yt-dlp.conf` in the GUI's install folder
  (beside the GUI executable, independent of where yt-dlp lives), falling back to the per-user config
  directory when that folder is not writable. They are rewritten whole from the option panel, and
  every download passes `--ignore-config`. The user's own yt-dlp configs are read-only and are read
  only when **Import** is pressed.
- Cookies are plain files at `Data/Cookies/<host>_cookies.txt`, normalised to Netscape format on
  import. They are kept by the GUI, independent of the yt-dlp on `PATH`; the opt-in checkbox alone
  decides whether `--cookies` is passed.
- Logs live in `Logs/` beside `Data/`: `Logs/gui/` records app-side events, `Logs/yt-dlp/` keeps
  yt-dlp's own output verbatim, including the one-shot `-J` run behind **fetch info**. One file per
  day each, seven days kept.
- The log page sets two levels. The GUI's own four steps decide what the app writes to `Logs/gui` and
  take effect at once — below that level nothing reaches the file, so turning it back up cannot
  recover the gap. The yt-dlp steps are the flags that exist (`-v`, `-q`, `-q --no-warnings`), apply to
  the next download (never to **fetch info**), and add `--progress` back so a quiet run still reports
  progress. Credentials
  never reach disk: `--proxy` passwords and URL query values are masked before a line is written.
- Uninstalling leaves `Data/` in place (the NSIS uninstaller only removes an empty install folder),
  so reinstalling picks the settings back up. The panel's stored copy lives in the WebView profile;
  when neither exists, the app reads `yt-dlp.conf` on first start.

## Credits

- [Tauri](https://tauri.app/): desktop framework
- [Vue 3](https://vuejs.org/): UI layer
- [yt-dlp](https://github.com/yt-dlp/yt-dlp): downloader
- [ffmpeg](https://ffmpeg.org/): stream muxing
- [Rayburst](https://github.com/AnInsomniacy/rayburst): Material 3 palette source

`yt-dlp` and `ffmpeg` are not bundled or linked. The Rust and npm packages are listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

## License

AGPL-3.0-only — see [LICENSE](LICENSE).

    Copyright (C) 2026 Vstory

A modified version that is distributed, or run as a network service, must publish its source under
the same licence; each release also ships the tag's source archive.
