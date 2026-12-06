# yt-dlp GUI

[English](README.md) · **简体中文** · [变更日志](CHANGELOG.zh-CN.md)

一个轻量的 Windows 桌面外壳，套在 [yt-dlp](https://github.com/yt-dlp/yt-dlp) 外面。粘贴链接、按下下载、看着它跑。

**什么都不打包。** 外壳调用的是你机器上已经装好的 `yt-dlp`。

## 环境要求

把下面这些放进 `PATH`：

| 工具 | 用途 |
|---|---|
| `yt-dlp` | 下载器本体（必需） |
| `ffmpeg` | 合并视频+音频、提取音频（多数格式必需） |
| Deno 或 Node ≥ 22 | yt-dlp ≥ 2025.11.12 的完整 YouTube 支持（可选） |

应用只**检测**它们、显示版本徽标，从不下载也不代管——要更新请自己来。

Windows 10/11 x64。需要 WebView2 运行时（Win11 自带；Win10 由安装程序拉起引导器）。

## 安装

从 [Releases](../../releases) 下载 `.exe`。构建产物没有代码签名，首次运行会被 SmartScreen 拦一下。

## 选项

下载页不再有格式选择器，也没有保存路径框——它们都在**选项**里，只有一个地方；每一行都把自己的
yt-dlp 参数写进 `Data/yt-dlp.conf`，参数名与实际开关同名。这里不发明任何东西，所以你在那个文件里
读到的一行，原样粘进 `yt-dlp` 命令行就能用。

| 分组 | 里面有什么 |
|---|---|
| **格式** | 下载什么、音频格式与质量、容器、排序、多流 |
| **输出** | 目录、文件名模板、缩略图 / 元数据 / 字幕的处理、归档 |
| **网络** | 代理、连接数、限速、重试、间隔、超时 |
| **附加** | SponsorBlock、章节 |

每个分组的长尾选项收在**高级**里。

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

`-f` 是唯一由多个控件合成的参数：**内容**和**最高高度**拼出一个表达式，**自定义表达式**非空时接管，
另外两个变灰。

## 开发

```sh
pnpm install
pnpm dev          # Vite 开发服务器（只有前端，没有 Tauri 窗口）
pnpm build        # 类型检查 + 打包
pnpm check:locales
```

所有 Rust 编译、`cargo check` 和 `cargo test` 都在 CI（`.github/workflows/build.yml`）里跑——
按设计本地不需要 Rust 工具链。`src-tauri/Cargo.lock` 由那个 job 生成并提交回来，不要手改。

## 进度

| 阶段 | 内容 | 状态 |
|---|---|---|
| P0 | 骨架、构建、CI | 完成 |
| P1 | `tools_status` + `probe`、格式列表 | 完成 |
| P2 | `start_download`、进度事件、任务列表、日志面板 | 完成 |
| P2.5 | Cookie 管理器：Netscape / JSON / 请求头导入（目录后在 P2.8 迁入 `Data/`） | 完成 |
| P2.6 | GUI 自有的配置（`Data/yt-dlp.conf`）、选项面板、单向导入 | 完成 |
| P2.7 | 面板扩到 37 行；下载页去掉格式选择器和保存框 | 完成 |
| P2.8 | 每日日志（`Logs/gui`、`Logs/yt-dlp`）、Cookie 目录迁入 `Data/` | 完成 |
| P3 | 打开目录、错误码映射、取消的细枝末节 | 下一步 |
| P4 | 完整 i18n、主题、窗口状态 | 计划中 |
| P5 | 首个正式版（NSIS） | 计划中 |

## 设计

- Tauri 2 + Vue 3 + TypeScript + Rust，渲染用 WebView2；NSIS 安装包保持在个位数 MB。
- `src/locales/en.json` 是界面文案的唯一真源；其他语言必须携带同一套键（`pnpm check:locales` 强制）。
- 下载进度只从 yt-dlp 的 `%(progress)j` JSON 行解析，视频信息只从 `-J` 解析；永不解析面向人的输出。
- Rust 侧只返回稳定的错误码，从不返回句子——所有文案都在语言文件里。
- 配置归 GUI 所有。它住在 GUI 自己安装目录下的 `Data/yt-dlp.conf`——放 GUI 可执行文件的那一层，
  绝不是 yt-dlp 所在的目录，所以 `PATH` 上换一个 yt-dlp 也挪不走它；那个目录不可写时落到用户的
  配置目录下。每次从选项面板整份重写，每次下载都带 `--ignore-config`——面板上显示的就是实际跑的。
  你自己的 yt-dlp 配置是只读的，且只在你按**导入**时才读。
- Cookie 是 `Data/Cookies/<host>_cookies.txt` 这样的纯文件，导入时一律规整成 Netscape 格式。
  它们归 GUI 管而不是归 yt-dlp 管：把 `PATH` 指向另一个 yt-dlp 不会把登录态带走，yt-dlp 还没装
  的时候面板照样能用。是否传 `--cookies` 只由那个勾选框决定。
- 日志与 `Data/` 平级，住在 `Logs/`：`Logs/gui/` 记应用自己做了什么，`Logs/yt-dlp/` 原样保留 yt-dlp
  的输出。两边都是每天一个文件、保留七天；只有把两边对着看，才知道一次下载为什么是那个结果。
- 日志面板里的 **调试** 开关对当前进程立即生效，不用重启。凭据永远不落盘：`--proxy` 的密码和
  URL 的查询参数在写行之前就被掩掉。
- 卸载会留下 `Data/`——NSIS 卸载器只删空的安装目录——所以重装能接回原来的设置。面板存的副本在
  WebView 配置里；连它也没了的时候，应用会在首次启动时读一遍 `yt-dlp.conf`。

## 致谢

- [Tauri](https://tauri.app/)——桌面框架
- [Vue 3](https://vuejs.org/)——界面层
- [yt-dlp](https://github.com/yt-dlp/yt-dlp)——负责下载
- [ffmpeg](https://ffmpeg.org/)——负责合并流
- [Rayburst](https://github.com/AnInsomniacy/rayburst)——本界面的 Material 3 配色取自该项目

`yt-dlp` 与 `ffmpeg` 都不打包、不链接，GUI 运行的是你 `PATH` 上那一份。Rust 与 npm 包列在
[THIRD-PARTY-NOTICES.zh-CN.md](THIRD-PARTY-NOTICES.zh-CN.md)。

## 许可

AGPL-3.0-only——见 [LICENSE](LICENSE)。

    Copyright (C) 2026 Vstory

修改后的版本一旦对外分发、或以网络服务的形式提供，就必须以同一许可证公开源码。每个 release
里既有由该 tag 构建的二进制，也有该 tag 的源码归档，后者就是它的「对应源码」。
