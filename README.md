# yt-dlp GUI

A thin Windows desktop shell for [yt-dlp](https://github.com/yt-dlp/yt-dlp). Paste a link, pick a format, watch it download.

**Nothing is bundled.** The shell calls the `yt-dlp` already installed on your machine.

## Requirements

Put these on `PATH`:

| Tool | Why |
|---|---|
| `yt-dlp` | the downloader itself (required) |
| `ffmpeg` | merging video+audio, audio extraction (required for most formats) |
| Deno or Node ≥ 22 | full YouTube support in yt-dlp ≥ 2025.11.12 (optional) |

The app only *detects* them and shows version badges. It never downloads or manages them — update them yourself.

Windows 10/11 x64. WebView2 Runtime is required (preinstalled on Win11; the installer pulls the bootstrapper on Win10).

## Install

Download the `.exe` from [Releases](../../releases). The build is not code-signed, so SmartScreen warns on first run.

## Development

```sh
pnpm install
pnpm dev          # Vite dev server (frontend only, no Tauri window)
pnpm build        # type-check + bundle
pnpm check:locales
pnpm tauri dev    # full app, needs the Rust toolchain
```

CI (`.github/workflows/`) builds and tests on GitHub runners — no local Rust toolchain is required to contribute.

## Design

- Tauri 2 + Vue 3 + TypeScript + Rust, WebView2 as the renderer; the NSIS installer stays in the single-digit MB range.
- `src/locales/en.json` is the single source of truth for UI strings; other locales must carry the same key set (`pnpm check:locales` enforces it).
- Download progress is parsed only from yt-dlp's `%(progress)j` JSON lines and video info only from `-J`; human-readable output is never parsed.
- The Rust side returns stable error codes, never sentences — all copy lives in the locale files.

## License

MIT. yt-dlp itself is Unlicense; this project only invokes it.
