# Changelog / 变更日志

Every entry is written twice: English first, then the same line in Chinese.
每一条变更都写两遍：先英文，同一句中文紧随其后。

The dates are the day each version was tagged. Everything before `0.1.0-alpha.1` was unreleased work
on the initial skeleton.
日期是打 tag 的那天。`0.1.0-alpha.1` 之前都是初始骨架阶段的工作，没有单独发版。

## Unreleased / 未发布

### Added / 新增

- **Daily log files.** `Logs/gui/` records what the app itself did; `Logs/yt-dlp/` keeps yt-dlp's own
  output verbatim. One file per day each, seven days kept, older ones pruned at startup.
  **每日日志文件。** `Logs/gui/` 记录应用自己做了什么；`Logs/yt-dlp/` 原样保留 yt-dlp 的输出。
  两边都是每天一个文件、保留七天，更早的在启动时清掉。
- **A Debug switch in the log panel**, taking effect on the running process at once, plus a shortcut
  that opens the log folder.
  **日志面板里的调试开关**，对当前进程立即生效；旁边还有一个直接打开日志目录的按钮。
- **Each download records the format it asked for and the format that actually ran**, so a silent
  fallback to a worse quality is visible afterwards.
  **每次下载都记下当初要的格式和实际跑的格式**，事后能看出它是否悄悄回落到了更差的画质。

### Changed / 变更

- **The cookie folder moved to `Data/Cookies`**, with a one-time migration out of the old
  `<yt-dlp dir>/Cookies` — copied, read back, compared, and only then removed from the old place.
  **Cookie 目录迁到 `Data/Cookies`**，并对旧的 `<yt-dlp 目录>/Cookies` 做一次性迁移——复制、回读、
  比对，全都对上了才删旧文件。
- **The option panel grew to 32 managed keys**, and the download page lost its format picker and
  save-folder box; the format now derives from **Content**, **Max height** and **Custom expression**.
  **选项面板扩到 32 个受管键**，下载页去掉了格式选择器和保存路径框；格式改由**内容**、
  **最高高度**和**自定义表达式**合成。
- **Downloads run against the GUI's own config only** — `--ignore-config` is always passed, so a
  config you keep for your own `yt-dlp` runs can never leak into a GUI download.
  **下载只走 GUI 自己的配置**——始终传 `--ignore-config`，你自己跑 yt-dlp 用的配置不会渗进 GUI 的下载。

### Fixed / 修复

- **Config files are decoded as BOM / UTF-8 / GB18030** instead of UTF-8 only, and a missing
  `# coding: utf-8` line is added when the file is rewritten.
  **配置文件按 BOM / UTF-8 / GB18030 解码**，而不是只认 UTF-8；文件被重写时，缺 `# coding: utf-8`
  的会补上。
- **The config files yt-dlp actually loads are read from a simulate probe** rather than guessed from
  the documented lookup order.
  **yt-dlp 实际加载的配置文件改用 simulate 探针读取**，不再按文档里的查找顺序去猜。
- **Reading yt-dlp's output continues past undecodable bytes** instead of closing the pipe and
  failing the download with a broken-pipe error.
  **读取 yt-dlp 输出时遇到无法解码的字节继续往下读**，不再关掉管道、让下载以 broken pipe 报错收场。

## [0.1.0-alpha.9](../../releases/tag/v0.1.0-alpha.9) — 2026-12-06

- A cancel button while editing an existing cookie file.
  编辑已有 cookie 文件时多了取消按钮。
- Reverted the lowercase cookie folder name from `0.1.0-alpha.8`.
  撤销了 `0.1.0-alpha.8` 里把 cookie 目录名改成小写的那条。

## [0.1.0-alpha.8](../../releases/tag/v0.1.0-alpha.8) — 2026-12-06

- The cookie folder name was lowercased.
  cookie 目录名改为全小写。

## [0.1.0-alpha.7](../../releases/tag/v0.1.0-alpha.7) — 2026-12-06

- Config files are read from yt-dlp itself via a simulate probe, not guessed.
  配置文件改为直接问 yt-dlp 要（simulate 探针），不再靠猜。
- Material 3 light palette.
  换成 Material 3 浅色配色。
- CodeQL defaults replaced by an advanced workflow that cancels superseded runs.
  CodeQL 从默认设置换成自定义工作流，并会取消被取代的运行。

## [0.1.0-alpha.6](../../releases/tag/v0.1.0-alpha.6) — 2026-12-06

- Shows the yt-dlp config that is actually in effect, copies the log panel to the clipboard, and
  detects cookie file domains.
  显示当前生效的 yt-dlp 配置、一键复制日志面板、识别 cookie 文件里的域名。
- Material 3 dark palette.
  换成 Material 3 深色配色。

## [0.1.0-alpha.5](../../releases/tag/v0.1.0-alpha.5) — 2026-12-06

- The NSIS installer ships with an English and a Chinese UI.
  NSIS 安装包提供中文与英文两套界面。

## [0.1.0-alpha.4](../../releases/tag/v0.1.0-alpha.4) — 2026-12-06

- Cookie manager with three import formats: Netscape, JSON, and a raw header string.
  Cookie 管理器，支持三种导入格式：Netscape、JSON 和原始请求头字符串。
- CI keeps the Rust cache on failure and prefers offline pnpm installs.
  CI 在失败时也保留 Rust 缓存，并优先离线安装 pnpm 依赖。

## [0.1.0-alpha.3](../../releases/tag/v0.1.0-alpha.3) — 2026-12-06

- Paste button, the JS runtime's name in the tool bar, and diagnostics on a failed probe.
  粘贴按钮、工具栏显示 JS 运行时的名字、探测失败时给出诊断信息。

## [0.1.0-alpha.2](../../releases/tag/v0.1.0-alpha.2) — 2026-12-06

- Dependency bumps and Dependabot configuration; runners pinned to `windows-2025` and `ubuntu-26.04`.
  依赖升级并接入 Dependabot；runner 镜像固定到 `windows-2025` 和 `ubuntu-26.04`。

## [0.1.0-alpha.1](../../releases/tag/v0.1.0-alpha.1) — 2026-12-06

- First working shell: Tauri 2 + Vue 3, tool detection for yt-dlp / ffmpeg / JS runtime, the format
  list from `-J`, downloads as child processes with live progress, a task list, and a log panel.
  第一个能跑的版本：Tauri 2 + Vue 3，检测 yt-dlp / ffmpeg / JS 运行时，从 `-J` 取格式列表，
  以子进程方式下载并显示实时进度，带任务列表和日志面板。
