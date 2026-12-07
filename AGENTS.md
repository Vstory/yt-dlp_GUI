# Project conventions

## Scope

Windows desktop shell around yt-dlp. Dependencies (`yt-dlp`, `ffmpeg`, JS runtime) come from the user's `PATH` — never bundle, download, or update them.

## Code rules

- **No text in Rust.** The backend returns stable error codes (`E_*`) and structured data; all user-facing strings live in `src/locales/`.
- `src/locales/en.json` is the source of truth. Every other locale must have the identical key set; `pnpm check:locales` is part of CI.
- **Never parse yt-dlp's human-readable output.** Progress comes from `%(progress)j` JSON lines (`PROGRESS ` prefix), metadata from `-J`.
- Spawn `yt-dlp` with `CREATE_NO_WINDOW` on Windows; one child process per task, tracked by `taskId`.
- The task queue lives in the frontend. Rust keeps only the child handle (`Tasks` map) plus the two reader threads; stdout EOF is what settles a task and emits `dl://done`.
- `README.md` and `CHANGELOG.md` are the English originals and the files GitHub shows; `README.zh-CN.md` and `CHANGELOG.zh-CN.md` mirror them, linked both ways at the top of each. A change to one belongs in the other in the same commit. `THIRD-PARTY-NOTICES.md` / `.zh-CN.md` follow the same rule.
- **Licensing.** `LICENSE` is AGPL-3.0-only; `Copyright (c) 2026 Vstory` is the only line to touch when the year moves. Distributing binaries obliges us to hand over the Corresponding Source: the tag's source archive sits on the same release page as the installer, so a build published anywhere else needs the source beside it. Adding a dependency or shipping a new bundled asset means adding it to both third-party notice files, with the license as its own manifest states it (check `crates.io` `versions[0].license` or npm `license`, do not guess). Programs that are only invoked from `PATH` go under the "never bundled" heading — invoking a program is not linking, so their licenses are the user's problem, not a distribution obligation of this one.
- **The changelog follows SemVer and Sandboxie's layout** — `## [<version>] - YYYY-MM-DD`, then `### Added` / `### Changed` / `### Fixed` / `### Removed`, one line per change opening with a lowercase verb (`added …`, `fixed …`, `moved …`; 新增 / 修复 / 将…). Group by what the change does, not by which commit carried it. Unreleased work sits under the *next* version number with a `??` day (`## [0.1.0-alpha.10] - 2026-12-??`) — never under a heading called "Unreleased". Entries are written as the work lands, not saved up for a release, and the top heading moves in the same commit as the version bump in `package.json` / `Cargo.toml`.
- **The GUI owns its yt-dlp settings.** They live in `Data/Config/yt-dlp.conf` inside the GUI's own install folder — the one holding the GUI executable, never the directory yt-dlp itself lives in — falling back to the per-user config dir when that folder is not writable; are rewritten whole from the option panel; and every download passes `--ignore-config`. The user's own configs are read-only — never write, transcode or leave a `.bak` next to them.
- The managed option list is `src/shared/ytdlpOptions.json`: `include_str!`-ed by Rust, imported by the frontend. Three hand-kept lists have to agree — the JSON, `rows` in `src/lib/options.ts`, and the panel order in `panel` — and a dev build warns on either kind of drift.
- Adding a row means: a `managed` entry in the JSON, a `rows` entry (group, label, control), a place in `panel`, and a `config.opt.*` key in both locale files.
- Seven keys belong to the derive layer and have no row with a control (`derivedKeys` in `options.ts`: `-f`, `-x`, `--retry-sleep`, `--sleep-interval`, `--max-sleep-interval`, `--sponsorblock-remove`, `--sponsorblock-mark`). `src/lib/derive.ts` writes them from its own state and clears them when that state says off; nothing else may set them.
- The panel has a ceiling — the five categories in `DESIGN-gui-options.md` §五 stay out: flags the GUI passes itself (`--newline`, `--encoding`, `--progress-template`, …), credentials, anything that execs a command, one-shot diagnostics, output formatting. A new row starts with an edit to that design doc.
- Logging is `src-tauri/src/logging.rs`: the `log` crate with a hand-written writer, no plugin. `Logs/gui` records what the GUI did, `Logs/yt-dlp` keeps yt-dlp's output verbatim (level markers added, text untouched); both are daily files that prune themselves after seven days. `enabled()` reads `log::max_level()` per record — that atomic is what the Debug switch flips, so caching a copy would break the switch.
- Everything reaching a log is redacted first: `--proxy` credentials and URL query values never touch disk. A new log line that carries user input goes through `logging::redact_*`.
- `-f` is no longer on the command line, so `format_option()` in `tasks.rs` reads it back out of the config in order to log what was requested. Change how `-f` reaches yt-dlp and that read has to keep working, or the log loses its only record of the requested format.
- The download command line carries only what the GUI needs for its own plumbing: `--ignore-config`, `--config-locations`, `--newline`, `--no-colors`, `--encoding utf-8`, `--progress-template`, and `--cookies` when enabled. `-P`, `-f` and `-x` must never appear there — they belong to the panel, reach yt-dlp through the config file, and repeating them silently overrides the panel. `src-tauri/tests/download_args.rs` pins this.
- Keep the bundle small: no UI framework, no bundling of binaries. Installer budget is 8 MB.

## Workflow

- Commit messages in English, one line, imperative.
- **All compilation happens in CI.** No maintainer machine has a Rust toolchain: `cargo check` / `cargo test` run in `build.yml`, never locally. Write Rust that you cannot compile here — the CI job is the compiler.
- `src-tauri/Cargo.lock` is generated by the `rust` job and committed back; never hand-edit it.
- `-J` parsing lives in `ytdlp::parse_probe_json` (pure function) and is covered by `src-tauri/tests/probe_parse.rs` against a recorded dump — no network in tests.
- Bump the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json` together.
- Release: push a `v*` tag → `release.yml` builds the NSIS installer on `windows-latest`.
