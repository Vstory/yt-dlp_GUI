#!/usr/bin/env python3
"""Compose the GitHub Release body from the changelog.

The body used to be hand-written inside release.yml and stayed at 0.1.0-alpha.9 while the app moved
several versions on. Taking the section out of CHANGELOG.zh-CN.md keeps one source: the same text a
reader finds in the repository. The install notes that never change stay here in the script.

Usage: `python3 .github/scripts/release_notes.py >> "$GITHUB_OUTPUT"`
"""

import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "src-tauri" / "tauri.conf.json"
CHANGELOG = ROOT / "CHANGELOG.zh-CN.md"

HEAD = (
    "Windows NSIS 安装包，未签名 —— SmartScreen 会拦，选「更多信息 → 仍要运行」。\n"
    "\n"
    "需要 PATH 上有 `yt-dlp`、`ffmpeg` 和一个 JS 运行时（`deno` 或 `node`），本程序不捆绑其中任何一个。\n"
    "\n"
)

TAIL = (
    "\n"
    "---\n"
    "\n"
    "Windows NSIS installer, unsigned — SmartScreen will warn: choose \"More info\" then \"Run anyway\".\n"
    "\n"
    "Needs `yt-dlp`, `ffmpeg` and a JS runtime (`deno` or `node`) on PATH; none of them are bundled.\n"
    "\n"
    "Per-release changes: see [CHANGELOG.md](CHANGELOG.md).\n"
)


def fail(message: str) -> int:
    print(f"::error::{message}", file=sys.stderr)
    return 1


def emit(payload: str, target: pathlib.Path | None) -> None:
    """Write the output block.

    Actions matches the heredoc delimiter against the raw bytes, so a Windows build must not
    translate `\n` into `\r\n` on the way out: `newline=""` keeps the line endings as written.
    """
    if target is None:
        sys.stdout.write(payload)
        return
    with target.open("a", encoding="utf-8", newline="") as fh:
        fh.write(payload)


def main(argv: list[str]) -> int:
    version = json.loads(MANIFEST.read_text(encoding="utf-8"))["version"]
    text = CHANGELOG.read_text(encoding="utf-8")

    heading = re.search(rf"^## \[{re.escape(version)}\][^\n]*$", text, re.M)
    if not heading:
        return fail(f"CHANGELOG.zh-CN.md has no section for {version}")
    # A placeholder date means the entry was written before the build was cut; shipping it that way
    # puts "2026-12-??" on the release page.
    if "??" in heading.group(0):
        return fail(f"the {version} entry still carries a placeholder date")

    section = re.search(
        rf"^## \[{re.escape(version)}\][^\n]*\n(.*?)(?=^## \[|\Z)", text, re.S | re.M
    )
    body = section.group(1).strip() if section else ""
    if not body:
        return fail(f"the {version} section carries no changes")

    target = pathlib.Path(argv[1]) if len(argv) > 1 else None
    emit("body<<NOTES_EOF\n" + (HEAD + body + TAIL).rstrip() + "\nNOTES_EOF\n", target)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
