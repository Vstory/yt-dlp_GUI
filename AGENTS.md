# Project conventions

## Scope

Windows desktop shell around yt-dlp. Dependencies (`yt-dlp`, `ffmpeg`, JS runtime) come from the user's `PATH` — never bundle, download, or update them.

## Code rules

- **No text in Rust.** The backend returns stable error codes (`E_*`) and structured data; all user-facing strings live in `src/locales/`.
- `src/locales/en.json` is the source of truth. Every other locale must have the identical key set; `pnpm check:locales` is part of CI.
- **Never parse yt-dlp's human-readable output.** Progress comes from `%(progress)j` JSON lines (`PROGRESS ` prefix), metadata from `-J`.
- Spawn `yt-dlp` with `CREATE_NO_WINDOW` on Windows; one child process per task, tracked by `taskId`.
- Keep the bundle small: no UI framework, no bundling of binaries. Installer budget is 8 MB.

## Workflow

- Commit messages in English, one line, imperative.
- Bump the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json` together.
- Release: push a `v*` tag → `release.yml` builds the NSIS installer on `windows-latest`.
