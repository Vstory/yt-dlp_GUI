# Third-party notices

This project is MIT-licensed — see [LICENSE](LICENSE). It stands on the work of others, listed
here. Nothing in this file changes the terms of those projects' own licenses.

## Bundled or linked into the installer

These ship inside the built application, so their notices travel with it.

| Component | License | What it does here |
|---|---|---|
| [Tauri](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT | application shell, IPC, the window itself |
| [tauri-plugin-clipboard-manager](https://github.com/tauri-apps/plugins-workspace) | Apache-2.0 OR MIT | clipboard reads and writes |
| [serde](https://github.com/serde-rs/serde) / [serde_json](https://github.com/serde-rs/json) | MIT OR Apache-2.0 | the command payloads and `yt-dlp -J` output |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | (Apache-2.0 OR MIT) AND BSD-3-Clause | decoding yt-dlp config files as UTF-8 / GB18030 |
| [tempfile](https://github.com/Stebalien/tempfile) | MIT OR Apache-2.0 | the per-download merged config copy |
| [shlex](https://github.com/comex/rust-shlex) | MIT OR Apache-2.0 | splitting the argv recorded next to a download |
| [log](https://github.com/rust-lang/log) | MIT OR Apache-2.0 | the `Logs/gui` and `Logs/yt-dlp` writers |
| [time](https://github.com/time-rs/time) | MIT OR Apache-2.0 | daily log file names and timestamps |
| [Vue 3](https://github.com/vuejs/core) | MIT | the whole frontend |
| [vue-i18n](https://github.com/intlify/vue-i18n) | MIT | `src/locales/*.json` and every string in the UI |
| [@tauri-apps/api](https://github.com/tauri-apps/tauri) / [plugin-clipboard-manager](https://github.com/tauri-apps/plugins-workspace) | Apache-2.0 OR MIT | the frontend half of the IPC above |

The application icons are the ones the Tauri project template ships, unchanged.

## Build-time only (not in the installer)

| Component | License |
|---|---|
| [Vite](https://github.com/vitejs/vite) | MIT |
| [TypeScript](https://github.com/microsoft/TypeScript) | Apache-2.0 |
| [Vitest](https://github.com/vitest-dev/vitest) | MIT |
| [vue-tsc](https://github.com/vuejs/language-tools) | MIT |
| [@vitejs/plugin-vue](https://github.com/vitejs/vite-plugin-vue) | MIT |
| [@tauri-apps/cli](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT |

## Called as external programs — never bundled

The GUI only detects these on your `PATH` and runs them as child processes. It never downloads,
ships, or updates them, and their licenses are yours to comply with, not something this project
distributes.

| Program | License | What it does here |
|---|---|---|
| [yt-dlp](https://github.com/yt-dlp/yt-dlp) | Unlicense | every download, every format list (`-J`), every progress line |
| [ffmpeg](https://ffmpeg.org/legal.html) | LGPL-2.1-or-later, or GPL-2.0-or-later depending on the build | muxing, remuxing, audio extraction |
| [Deno](https://github.com/denoland/deno) / [Node.js](https://github.com/nodejs/node) ≥ 22 | MIT | the JavaScript runtime yt-dlp needs for full YouTube support |

## Platform components

| Component | Terms |
|---|---|
| [Microsoft Edge WebView2 Runtime](https://learn.microsoft.com/microsoft-edge/webview2/) | Microsoft's redistribution terms. Preinstalled on Windows 11; on Windows 10 the installer pulls the bootstrapper. |
| [NSIS](https://nsis.sourceforge.io/License_page) | zlib/libpng, with the exception that permits use in installers. Builds the `.exe`. |

## Design

The palette follows Google's [Material 3](https://m3.material.io/) tonal surfaces; `src/styles/main.css`
names the seed colour in a comment. Material 3 is a specification, not code lifted from anywhere.

The seed colour and the surface ramp are borrowed from [Rayburst](https://github.com/AnInsomniacy/rayburst)
(MIT). No source code was copied from it; the colours were matched by eye against a running copy.

## Thanks

To the maintainers of all of the above. A desktop shell that calls `yt-dlp` well is mostly a job of
understanding what `yt-dlp` already does — reading its source and its issue tracker answered far more
questions here than any documentation summary could.
