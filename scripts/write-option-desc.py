#!/usr/bin/env python3
"""Writes the `config.desc` translations from the option help, one paragraph per panel row.

English is generated from `src/shared/optionHelp.json` (the same file `src-tauri` ships as data), so
the panel never shows a hand-copied paraphrase that can drift from yt-dlp's own wording. Chinese is
hand-written below: it is a translation of that paragraph, not a second opinion about it.

    scripts/write-option-desc.py           # report what would change
    scripts/write-option-desc.py --write   # rewrite the `config.desc` block of both locales

Re-run after `extract-option-help.py --write`, then run `npm run check:locales`.
"""

import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HELP = ROOT / "src" / "shared" / "optionHelp.json"
OPTIONS_TS = ROOT / "src" / "lib" / "options.ts"
LOCALES = {"en": ROOT / "src" / "locales" / "en.json", "zh-CN": ROOT / "src" / "locales" / "zh-CN.json"}

# One sentence per row: what the flag does, in the panel's voice. terse by intent — the English
# side already carries yt-dlp's full paragraph, and this is the same text said in Chinese.
ZH = {
    "formatExpr": "视频格式代码，详见 FORMAT SELECTION 一节。",
    "audioOnly": "把视频文件转成纯音频文件（需要 ffmpeg 与 ffprobe）。",
    "audioFormat": "配合 -x 时把音频转成哪种格式。当前支持：best（默认）、aac、alac、flac、m4a、mp3、opus、vorbis、wav。可以像 --remux-video 那样用 / 写多条规则。",
    "audioQuality": "配合 -x 转换时给 ffmpeg 的音频质量。VBR 填 0（最好）到 10（最差），也可以直接写 128K 这样的码率（默认 5）。",
    "mergeOutputFormat": "合并音视频时可用的容器，用 / 分隔，例如 \"mp4/mkv\"。不需要合并时忽略。当前支持：avi、flv、mkv、mov、mp4、webm。",
    "remuxVideo": "必要时把视频重封装进别的容器（当前支持：avi、flv、gif、mkv、mov、mp4、webm，以及 aac、aiff、alac、flac、m4a、mka、mp3、ogg、opus、vorbis、wav）。目标容器不支持该编码时会失败。可以写多条规则，例如 \"aac>m4a/mov>mp4/mkv\" 表示 aac 转 m4a、mov 转 mp4、其余转 mkv。",
    "formatSort": "按给出的字段排序候选格式，详见 Sorting Formats 一节。",
    "videoMultistreams": "允许把多条视频流合并进同一个文件。",
    "audioMultistreams": "允许把多条音频流合并进同一个文件。",
    "paths": "文件下载到哪里。用冒号分隔「文件类型: 路径」，类型与 -o 支持的相同，另外可以写 home（默认）和 temp：所有中间文件先下到 temp，下完再移到 home。给了绝对路径的 -o 时本项被忽略。",
    "output": "输出文件名模板，详见 OUTPUT TEMPLATE 一节。",
    "writeThumbnail": "把封面图写到磁盘上。",
    "embedThumbnail": "把封面图嵌进视频里当封面。",
    "embedMetadata": "把元数据写进视频文件。文件里有章节或 infojson 时一并写入，除非用了 --no-embed-chapters / --no-embed-info-json（别名 --add-metadata）。",
    "noMtime": "不用 Last-modified 头设置文件修改时间（默认）。",
    "convertThumbnails": "把封面图转成别的格式（当前支持：jpg、png、webp）。可以像 --remux-video 那样写多条规则。用 \"--convert-thumbnails none\" 关闭转换（默认）。",
    "writeInfoJson": "把视频元数据写成 .info.json 文件（可能含个人信息）。",
    "writeSubs": "把字幕写成文件。",
    "writeAutoSubs": "把自动生成的字幕也写成文件（别名 --write-automatic-subs）。",
    "subLangs": "要下载哪些语言的字幕（可写正则）或 \"all\"，逗号分隔，例如 --sub-langs \"en.*,ja\"，其中 \"en.*\" 按正则匹配以 en 开头的语言。语言代码前加 \"-\" 可排除，例如 --sub-langs all,-live_chat。用 --list-subs 可列出可用语言标签。",
    "convertSubs": "把字幕转成别的格式（当前支持：ass、lrc、srt、vtt）。用 \"--convert-subs none\" 关闭转换（默认）（别名 --convert-subtitles）。",
    "embedSubs": "把字幕嵌进视频（仅限 mp4、webm、mkv）。",
    "keepVideo": "后处理完成后保留中间视频文件。",
    "noOverwrites": "不覆盖任何已存在的文件。",
    "downloadArchive": "只下载档案文件里没有的视频，并把下过的视频 ID 记进这个文件。",
    "proxy": "走指定的 HTTP/HTTPS/SOCKS 代理。SOCKS 代理要写对协议头，例如 socks5://user:pass@127.0.0.1:1080/。传空字符串（--proxy \"\"）表示直连。",
    "userAgent": "每个请求发送的浏览器标识。GUI 写成 --add-headers 行，因为 yt-dlp 把自带的 --user-agent 藏了起来。",
    "forceIpv4": "所有连接都走 IPv4。",
    "concurrent": "dash/hlsnative 视频同时下载的分片数（默认 1）。",
    "limitRate": "最大下载速率，单位字节每秒，例如 50K 或 4.2M。",
    "retries": "重试次数（默认 10），或写 \"infinite\"。",
    "fragmentRetries": "单个分片的重试次数（默认 10），或写 \"infinite\"（DASH、hlsnative、ISM）。",
    "retrySleep": "重试之间的等待秒数，可在前面加适用类型（http（默认）、fragment、file_access、extractor）。可写数字、linear=START[:END[:STEP=1]] 或 exp=START[:END[:BASE=2]]。可多次使用，分别为不同类型设置，例如 --retry-sleep linear=1::2 --retry-sleep fragment:exp=1:20。",
    "sleepInterval": "每次下载前等待的秒数。与 --max-sleep-interval 同用时表示最短等待（别名 --min-sleep-interval）。",
    "maxSleepInterval": "最长等待秒数，只能与 --min-sleep-interval 一起用。",
    "fileAccessRetries": "文件访问出错时重试几次（默认 3），或写 \"infinite\"。",
    "throttledRate": "低于这个下载速率（字节每秒）就认为被限速，重新提取视频数据，例如 100K。",
    "socketTimeout": "放弃之前等待的秒数。",
    "remoteComponents": "允许 yt-dlp 必要时从网上获取的远程组件。用官方可执行文件、或装了足够新版本的 yt-dlp-ejs 时不需要本项。可多次使用以允许多个组件。支持的取值：ejs:npm（来自 npm 的外部 JS 组件）、ejs:github（来自 yt-dlp-ejs GitHub 的外部 JS 组件）。默认不允许任何远程组件。",
    "sponsorRemove": "要从视频文件里去掉的 SponsorBlock 类别，逗号分隔。同一类别既标记又移除时，移除优先。语法与可用类别同 --sponsorblock-mark，但 \"default\" 指 \"all,-filler\"，且没有 poi_highlight 与 chapter。",
    "sponsorMark": "要为其生成章节的 SponsorBlock 类别，逗号分隔。可用类别：sponsor、intro、outro、selfpromo、preview、filler、interaction、music_offtopic、hook、poi_highlight、chapter、all，以及 default（=all）。类别前加 \"-\" 表示排除。类别说明见 yt-dlp 的 wiki。例如 --sponsorblock-mark all,-preview。",
    "embedChapters": "给视频文件加章节标记（别名 --add-chapters）。",
    "jsRuntimes": "额外启用的 JS 运行时，可顺带给运行时位置（可执行文件路径或所在目录）。可多次使用以启用多个。支持的运行时按优先级从高到低：deno、node、quickjs、bun，默认只启用 deno。会使用「已启用且可用」中优先级最高的那个；deno 可用时想用更低优先级的，要先传 --no-js-runtimes 再启用别的。",
    "ignoreErrors": "忽略下载与后处理错误。即使后处理失败，这次下载也算成功。",
    "breakOnExisting": "遇到 --download-archive 给的档案里已有的视频时停止下载。",
    "breakPerInput": "让 --max-downloads、--break-on-existing、--break-match-filters 与 autonumber 按每个输入链接重置。",
    "continueDownload": "继续下了一半的文件与分片（默认）。",
}


def label_map():
    """Row key -> `config.*` label, read from the panel's own table in `options.ts`."""
    lines = OPTIONS_TS.read_text(encoding="utf-8").splitlines()
    out = {}
    for index, line in enumerate(lines):
        match = re.match(r"\s*'(-{1,2}[\w-]+)':\s*\{", line)
        if not match:
            continue
        block, cursor = line, index
        while "label:" not in block and cursor + 1 < len(lines):
            cursor += 1
            block += lines[cursor]
            if lines[cursor].strip() == "},":
                break
        found = re.search(r"label:\s*'([^']+)'", block)
        if found:
            out[match.group(1)] = found.group(1)
    return out


def literal(text):
    """vue-i18n reads `@` as a linked message and `|` as a plural, so yt-dlp's example URLs and
    pipes have to be wrapped in the literal syntax; the panel still shows the bare character."""
    return text.replace("@", "{'@'}").replace("|", "{'|'}")


def build():
    help_text = json.loads(HELP.read_text(encoding="utf-8"))["options"]
    labels = label_map()
    english = {labels[key]: literal(entry["help"]) for key, entry in help_text.items() if key in labels}
    unknowable = [label for label in labels.values() if label not in ZH]
    unknown_key = [label for label in ZH if label not in labels.values()]
    return english, unknowable, unknown_key


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--check", action="store_true", help="fail when a locale differs from what would be written")
    args = parser.parse_args()

    english, missing_zh, stray_zh = build()
    for label in missing_zh:
        print("no Chinese text for %s" % label)
    for label in stray_zh:
        print("Chinese text for %s matches no row" % label)

    payload = {"en": english, "zh-CN": {label: literal(ZH[label]) for label in english if label in ZH}}

    if args.check:
        stale = []
        for language, desc in payload.items():
            current = json.loads(LOCALES[language].read_text(encoding="utf-8"))["config"].get("desc", {})
            for label in sorted(set(desc) | set(current)):
                if desc.get(label) != current.get(label):
                    stale.append("%s/%s" % (language, label))
        for label in stale:
            print("out of date: config.desc.%s" % label)
        print("%d rows checked, %d stale" % (len(english), len(stale)))
        return 1 if stale or missing_zh or stray_zh else 0

    if not args.write:
        print("%d rows; %d untranslated" % (len(english), len(missing_zh)))
        return 1 if missing_zh or stray_zh else 0

    for language, desc in payload.items():
        path = LOCALES[language]
        data = json.loads(path.read_text(encoding="utf-8"))
        config = data["config"]
        rebuilt = {}
        for key, value in config.items():
            if key == "desc":
                continue
            if key == "hint":
                rebuilt["desc"] = desc
            rebuilt[key] = value
        data["config"] = rebuilt
        path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print("wrote %s.config.desc: %d rows" % (language, len(desc)))
    return 1 if missing_zh or stray_zh else 0


if __name__ == "__main__":
    raise SystemExit(main())
