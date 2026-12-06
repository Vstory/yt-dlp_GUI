# 第三方声明

本项目以 MIT 许可发布——见 [LICENSE](LICENSE)。它站在别人的工作之上，逐个列在这里。本文件不改变
这些项目自身许可的任何条款。

## 随安装包分发或静态链接

这些会打包进构建产物，因此它们的声明随产物一起走。

| 组件 | 许可 | 在本项目里的作用 |
|---|---|---|
| [Tauri](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT | 应用外壳、IPC、窗口本身 |
| [tauri-plugin-clipboard-manager](https://github.com/tauri-apps/plugins-workspace) | Apache-2.0 OR MIT | 剪贴板读写 |
| [serde](https://github.com/serde-rs/serde) / [serde_json](https://github.com/serde-rs/json) | MIT OR Apache-2.0 | 命令载荷与 `yt-dlp -J` 的输出 |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | (Apache-2.0 OR MIT) AND BSD-3-Clause | 按 UTF-8 / GB18030 解码 yt-dlp 配置文件 |
| [tempfile](https://github.com/Stebalien/tempfile) | MIT OR Apache-2.0 | 每次下载的那份合并配置副本 |
| [shlex](https://github.com/comex/rust-shlex) | MIT OR Apache-2.0 | 拆分随下载记录留存的 argv |
| [log](https://github.com/rust-lang/log) | MIT OR Apache-2.0 | `Logs/gui` 与 `Logs/yt-dlp` 的写入 |
| [time](https://github.com/time-rs/time) | MIT OR Apache-2.0 | 日志文件的日期命名与时间戳 |
| [Vue 3](https://github.com/vuejs/core) | MIT | 整个前端 |
| [vue-i18n](https://github.com/intlify/vue-i18n) | MIT | `src/locales/*.json` 与界面上的每一句文案 |
| [@tauri-apps/api](https://github.com/tauri-apps/tauri) / [plugin-clipboard-manager](https://github.com/tauri-apps/plugins-workspace) | Apache-2.0 OR MIT | 上面那些 IPC 的前端一半 |

应用图标是 Tauri 项目模板自带的那套，未作改动。

## 仅构建期使用（不进安装包）

| 组件 | 许可 |
|---|---|
| [Vite](https://github.com/vitejs/vite) | MIT |
| [TypeScript](https://github.com/microsoft/TypeScript) | Apache-2.0 |
| [Vitest](https://github.com/vitest-dev/vitest) | MIT |
| [vue-tsc](https://github.com/vuejs/language-tools) | MIT |
| [@vitejs/plugin-vue](https://github.com/vitejs/vite-plugin-vue) | MIT |
| [@tauri-apps/cli](https://github.com/tauri-apps/tauri) | Apache-2.0 OR MIT |

## 作为外部程序调用——从不打包

GUI 只在你的 `PATH` 上检测它们、以子进程方式运行，从不下载、不分发、不代管。它们的许可由你自己
遵守，本项目不分发它们。

| 程序 | 许可 | 在本项目里的作用 |
|---|---|---|
| [yt-dlp](https://github.com/yt-dlp/yt-dlp) | Unlicense | 每一次下载、每一次格式列表（`-J`）、每一行进度 |
| [ffmpeg](https://ffmpeg.org/legal.html) | LGPL-2.1-or-later，或视构建为 GPL-2.0-or-later | 合并、重封装、提取音频 |
| [Deno](https://github.com/denoland/deno) / [Node.js](https://github.com/nodejs/node) ≥ 22 | MIT | yt-dlp 完整支持 YouTube 所需的 JavaScript 运行时 |

## 平台组件

| 组件 | 条款 |
|---|---|
| [Microsoft Edge WebView2 运行时](https://learn.microsoft.com/microsoft-edge/webview2/) | 微软的分发条款。Win11 自带；Win10 由安装程序拉起引导器。 |
| [NSIS](https://nsis.sourceforge.io/License_page) | zlib/libpng，附带允许用于安装程序的例外条款。它负责生成 `.exe`。 |

## 设计

配色取自 Google [Material 3](https://m3.material.io/) 的色调表面；`src/styles/main.css` 在注释里
写明了种子色。Material 3 是一份规范，不是从某处搬来的代码。

种子色与表面色阶取自 [Rayburst](https://github.com/AnInsomniacy/rayburst)（MIT）。没有从它复制源码，
色值是照着运行中的界面用眼睛对出来的。

## 致谢

感谢上面所有这些项目的维护者。一个把 `yt-dlp` 用好的桌面外壳，大半功夫是搞清 `yt-dlp` 本来
怎么做事——读它的源码与 issue 列表，比任何二手文档摘要都更管用。
