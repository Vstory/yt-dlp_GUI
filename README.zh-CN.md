# yt-dlp GUI

[English](README.md) · **简体中文** · [变更日志](CHANGELOG.zh-CN.md)

一个轻量的 Windows 桌面外壳，套在 [yt-dlp](https://github.com/yt-dlp/yt-dlp) 外面。

**不随包分发。** 外壳调用 `PATH` 上的 `yt-dlp`。

## 环境要求

把下面这些放进 `PATH`：

| 工具 | 用途 |
|---|---|
| `yt-dlp` | 下载器本体（必需） |
| `ffmpeg` | 合并视频+音频、提取音频（多数格式必需） |
| Deno 或 Node ≥ 22 | yt-dlp ≥ 2025.11.12 的完整 YouTube 支持（可选） |

应用只**检测**它们、显示版本徽标，不下载、不更新。

Windows 10/11 x64。需要 WebView2 运行时（Win11 自带；Win10 由安装程序拉起引导器）。

## 安装

从 [Releases](../../releases) 下载 `.exe`。构建产物没有代码签名，首次运行会被 SmartScreen 拦截。

## 界面

左侧栏后面四个视图，切换不丢各自的状态：在**任务**页跑着的下载，去**配置**页改选项也照常报进度。

| 视图 | 装什么 |
|---|---|
| **新建下载** | URL 输入、Cookie 开关、媒体信息卡、下载按钮 |
| **任务** | 全部任务，按 全部 / 进行中 / 已完成 / 失败 分类并带计数；每行可重试、取消、打开目录 |
| **配置** | 七个分组各一张卡片，可折叠；每行带 yt-dlp 自己的说明、默认/已设置徽章与重置按钮，另有导入与配置文件路径 |
| **日志** | 两个日志文件合并成的一条时间线，可按来源、级别与文本筛选 |

窗口里没有浏览器的东西：文本输入区之外右键不出菜单，F5 / Ctrl+R / Ctrl+P / Ctrl+F / F12 全部无响应。
其中 Ctrl+R 最要紧 —— 它会重载 WebView，把正在跑的 `yt-dlp` 进程变成孤儿，任务队列还会把它们显示成「已中断」。

## 选项

下载页不再有格式选择器，也没有保存路径框——它们都在**选项**里，只有一个地方；每一行都把自己的 yt-dlp 参数写进 `Data/Config/yt-dlp.conf`，参数名与实际开关同名。文件里的一行可直接作为 `yt-dlp` 命令行参数使用。

| 分组 | 里面有什么 |
|---|---|
| **格式** | 下载什么、音频格式与质量、容器、排序、多流 |
| **下载** | 目录、文件名模板、覆盖策略、下载档案、断点续传 |
| **字幕** | 写出、语言选择、格式转换与内嵌 |
| **元数据** | 缩略图、元数据、文件时间、`.info.json` |
| **网络** | 代理、请求头、连接数、限速、重试、间隔、超时 |
| **后处理** | 保留原视频、SponsorBlock、章节 |
| **附加** | JS 运行时、远程组件、错误处理、停止条件 |

分组可折叠，组头各自带两枚计数——本组有几行设了值、有几行待修正——收起的组因此藏不住错误。
含错值的组会自己展开，侧栏的红角标统计的是同一批行。

### 每一行写了什么

| 行 | 参数 |
|---|---|
| 下载 | `-f` —— 由**内容** + **最高高度** + **自定义表达式**合成 |
| 仅音频 | `-x` |
| 音频格式、音频质量 | `--audio-format`、`--audio-quality` |
| 合并容器、重封装 | `--merge-output-format`、`--remux-video` |
| 排序 | `-S` |
| 多流 | `--video-multistreams`、`--audio-multistreams` |
| 目录 | `-P` |
| 文件名 | `-o` |
| 缩略图 | `--write-thumbnail`、`--embed-thumbnail`、`--convert-thumbnails` |
| 元数据 | `--embed-metadata`、`--no-mtime`、`--write-info-json` |
| 字幕 | `--write-subs`、`--sub-langs`、`--embed-subs` |
| 保留原文件、不覆盖、归档 | `-k`、`--no-overwrites`、`--download-archive` |
| 代理 | `--proxy` |
| 连接数 | `-N` |
| 限速 | `-r` |
| 重试 | `-R`、`--fragment-retries`、`--file-access-retries` |
| 重试间隔 | `--retry-sleep` |
| 请求间隔 | `--sleep-interval`、`--max-sleep-interval` |
| 限流阈值、Socket 超时 | `--throttled-rate`、`--socket-timeout` |
| SponsorBlock | `--sponsorblock-remove`、`--sponsorblock-mark` |
| 章节 | `--embed-chapters` |

`-f` 是唯一由多个控件合成的参数：**内容**和**最高高度**拼出一个表达式，**自定义表达式**非空时接管，另外两个变灰。
这三行和面板自己合成的另外四行（重试间隔、下载间等待、SponsorBlock、类别）用与普通选项行相同的版式，只是名字下面那条虚线提醒你它们不是 yt-dlp 的参数。

### 哪些值会被校验

一个值会被拦两次：离开输入框时一次，写进文件前在 Rust 里再一次。第二遍拦的是没走第一遍的那些路径——旧版本留下的 conf、手工编辑、导入。它返回 `E_OPTION_INVALID:<flag>:<rule>`，文件原样不动。

取值只有几种常见写法的行，输入框下面有一排建议值；点一下填入，再点一下已选中的那个即清空该行。

| 按什么判 | 哪些行 | 理由 |
|---|---|---|
| 不判 | `-f`、`-S`、`--user-agent` | 格式选择器和 UA 无法用规则覆盖 |
| 固定取值集 | `--audio-format`、`--merge-output-format`、`--remux-video`、`--convert-thumbnails`、`--convert-subs`、`--sponsorblock-remove`、`--sponsorblock-mark` | yt-dlp 取的是固定列表，含 `aac>m4a/mkv` 与 `all,-filler` 这类写法 |
| 计数，有时带上下界 | `-N`、`-R`、`--fragment-retries`、`--file-access-retries`、`--sleep-interval`、`--max-sleep-interval`、`--socket-timeout` | 形状错了不是偏好问题，是这次下载必然失败 |
| 看着不像语法但其实有语法 | `--audio-quality`、`-r`、`--throttled-rate`、`--retry-sleep`、`--proxy`、`--sub-langs`、`--js-runtimes`、`--remote-components` | `128K`、`exp=1:20`、`en.*` 都是合法值 |
| 路径或模板 | `-P`、`-o`、`--download-archive` | Windows 拒 `< > : " \| ? *`，盘符是唯一豁免的冒号 |

有三处是故意留的空子，每一处都对应一种不该发生的误拦。`-f` 与 `-S` 不校验：格式表达式用规则盖不住，猜错就会把能用的值判红。Linux 与 macOS 上的路径只拦 NUL 字节——`:` 与 `?` 在那儿是普通字符，`-P /home/me/Downloads:1` 必须保持合法。`--user-agent` 完全不判。

## 开发

```sh
pnpm install
pnpm dev          # Vite 开发服务器（只有前端，没有 Tauri 窗口）
pnpm build        # 类型检查 + 打包
pnpm check:locales
```

所有 Rust 编译、`cargo check` 和 `cargo test` 都在 CI（`.github/workflows/build.yml`）里跑——按设计本地不需要 Rust 工具链。`src-tauri/Cargo.lock` 由那个 job 生成并提交回来，不要手改。

## 进度

| 阶段 | 内容 | 状态 |
|---|---|---|
| P0 | 骨架、构建、CI | 完成 |
| P1 | `tools_status` + `probe`、格式列表 | 完成 |
| P2 | `start_download`、进度事件、任务列表、日志面板 | 完成 |
| P3 | 打开目录、错误码映射、取消的边界情形 | 完成 |
| P4 | 完整 i18n、主题、窗口状态 | 完成 |
| P5 | 首个正式版（NSIS） | alpha 系列迭代中 |

P2 分四批做完：

- 下载链路：`start_download`、进度事件、任务列表、日志面板。
- Cookie 管理器：Netscape / JSON / 请求头导入，目录后迁入 `Data/Cookies`。
- 配置与选项：GUI 自有的 `Data/Config/yt-dlp.conf`、单向导入；37 个受管键；下载页不含格式选择器与保存框。
- 每日日志：`Logs/gui` 与 `Logs/yt-dlp` 每天一个文件、保留七天。

## 设计

- Tauri 2 + Vue 3 + TypeScript + Rust，渲染用 WebView2；NSIS 安装包保持在个位数 MB。
- `src/locales/en.json` 是界面文案的唯一真源；其他语言必须携带同一套键（`pnpm check:locales` 强制）。
- 下载进度只从 yt-dlp 的 `%(progress)j` JSON 行解析，视频信息只从 `-J` 解析；永不解析面向人的输出。
- Rust 侧只返回稳定的错误码，从不返回句子——所有文案都在语言文件里。
- 配置归 GUI 所有，位于 GUI 安装目录下的 `Data/Config/yt-dlp.conf`（与 GUI 可执行文件同层，与 yt-dlp 所在目录无关）；该目录不可写时落在用户配置目录。每次从选项面板整份重写，每次下载都带 `--ignore-config`。用户自己的 yt-dlp 配置只读，仅在按**导入**时读取。
- Cookie 是 `Data/Cookies/<host>_cookies.txt` 纯文件，导入时统一规整为 Netscape 格式。Cookie 由 GUI 保管，与 `PATH` 上的 yt-dlp 无关；`--cookies` 是否传入由对应勾选框决定。
- 日志与 `Data/` 平级，住在 `Logs/`：`Logs/gui/` 记录应用侧事件，`Logs/yt-dlp/` 原样保留 yt-dlp 的输出，包括**读取信息**那一次 `-J` 调用。两边都是每天一个文件、保留七天。
- 日志页设两档级别。GUI 自己那四档决定往 `Logs/gui` 里写什么、立即生效——低于该级别的行不会落盘，调回来也补不回这段空白。
  yt-dlp 那四档只能用 yt-dlp 真有的开关（`-v`、`-q`、`-q --no-warnings`），对下一个下载生效（读取信息不受它管），并会补上 `--progress`，
  免得静默档把进度也一起关掉。凭据不落盘：`--proxy` 的密码和 URL 的查询参数在写行之前就被掩掉。
- 卸载保留 `Data/`（NSIS 卸载器只删空的安装目录），重装可接回原有设置。面板副本存于 WebView 配置；两者都不存在时，首次启动读取 `yt-dlp.conf`。

## 致谢

- [Tauri](https://tauri.app/)：桌面框架
- [Vue 3](https://vuejs.org/)：界面层
- [yt-dlp](https://github.com/yt-dlp/yt-dlp)：下载器
- [ffmpeg](https://ffmpeg.org/)：音视频合并
- [Rayburst](https://github.com/AnInsomniacy/rayburst)：Material 3 配色来源

`yt-dlp` 与 `ffmpeg` 不打包、不链接。Rust 与 npm 包列在 [THIRD-PARTY-NOTICES.zh-CN.md](THIRD-PARTY-NOTICES.zh-CN.md)。

## 许可

AGPL-3.0-only——见 [LICENSE](LICENSE)。

    Copyright (C) 2026 Vstory

对外分发或以网络服务形式提供时，须以同一许可证公开源码；每个 release 同时提供对应 tag 的源码归档。
