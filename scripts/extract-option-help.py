#!/usr/bin/env python3
"""Extracts the yt-dlp `--help` text for every managed option into `src/shared/optionHelp.json`.

The GUI's option panel needs one paragraph per row saying what the flag *is*; that text belongs to
yt-dlp, not to us, and transcribing 46 paragraphs by hand invites drift. `--help` is parsed here
instead: the option line, then every continuation line indented to the help column, stopped at the
next option, blank line or section heading (`Subtitle Options:` and friends — those headings sit at
the same indent as option lines and would otherwise be glued onto the previous paragraph).

`--add-headers` is hand-written: yt-dlp documents the general "add any header" flag, but the row is
about the User-Agent header specifically, and its own `--user-agent` spelling is hidden from help.
Entries marked `"source": "manual"` survive `--write`; everything else is regenerated.

    scripts/extract-option-help.py            # print what would change
    scripts/extract-option-help.py --write    # rewrite src/shared/optionHelp.json

Pass `--ytdlp "python -m yt_dlp"` to point at a different installation.
"""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MANIFEST = ROOT / "src" / "shared" / "ytdlpOptions.json"
OUT = ROOT / "src" / "shared" / "optionHelp.json"

OPTION_LINE = re.compile(r"^( +)(-\S.*?)( {2,})(\S.*)$")
SECTION_LINE = re.compile(r"^ {0,4}\S[^:]*:\s*$")
# Footnotes close the help body: `[1] https://…`. They are not part of any option's paragraph, and
# their URLs are hard-wrapped mid-word, so gluing them on produces text nobody can read.
FOOTNOTE = re.compile(r"^\[\d+\]")
# yt-dlp folds its footnotes into the paragraph they belong to: `… all,-preview [1] https://…`, with
# the URL hard-wrapped mid-word. Nothing after `[n] http` is prose, so the tail is dropped.
FOOTNOTE_TAIL = re.compile(r"\s*\[\d+\]\s+https?://.*$")
# `(default: 10)`, `(default 5)` and `(default is 10)` all say the same thing.
DEFAULT = re.compile(r"\(default(?::|\s+is)?\s*([^)]*)\)", re.IGNORECASE)


def managed_specs():
    """(key, aliases) per row. An alias is a fallback spelling for the same row, never a row of its
    own: `--srt-langs` and `--min-sleep-interval` exist only as aliases in help."""
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    return [(spec["key"], spec.get("aliases") or []) for spec in manifest["managed"]]


def split_option_line(line):
    """`  -f, --format FORMAT   Video format code ...` -> (tokens, help, column)."""
    match = OPTION_LINE.match(line.expandtabs())
    if not match:
        return None
    tokens = match.group(2).split(", ")
    return tokens, match.group(4), match.start(4)


def parse_help(text):
    """Option spelling -> one paragraph, wrapped lines joined with a single space."""
    lines = text.expandtabs().splitlines()
    out = {}
    index = 0
    while index < len(lines):
        parsed = split_option_line(lines[index])
        index += 1
        if not parsed:
            continue
        tokens, first, column = parsed
        paragraph = [first]
        while index < len(lines):
            line = lines[index]
            if not line.strip() or SECTION_LINE.match(line) or FOOTNOTE.match(line.strip()):
                break
            if split_option_line(line):
                break
            if len(line) - len(line.lstrip()) < column:
                break
            paragraph.append(line.strip())
            index += 1
        # A line ending in `-` is a flag cut in half by the help formatter (`--sub-` / `langs`), not
        # a hyphenated word: joining with a space would invent `--sub- langs`.
        body = paragraph[0].strip()
        for part in paragraph[1:]:
            part = part.strip()
            body = body + part if body.endswith("-") else body + " " + part
        body = body.strip()
        body = FOOTNOTE_TAIL.sub("", body).strip()
        for token in tokens:
            out.setdefault(token.split(" ")[0], body)
    return out


def default_of(body):
    match = DEFAULT.search(body)
    return match.group(1).strip() if match else None


def manual_entries():
    if not OUT.exists():
        return {}
    data = json.loads(OUT.read_text(encoding="utf-8"))
    return {
        key: entry
        for key, entry in data.get("options", {}).items()
        if entry.get("source") == "manual"
    }


def collect(ytdlp):
    text = subprocess.run(
        [*ytdlp.split(), "--help"],
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    parsed = parse_help(text)
    entries = manual_entries()
    missing = []
    for key, aliases in managed_specs():
        if key in entries:
            continue
        body = parsed.get(key) or next((parsed[a] for a in aliases if a in parsed), None)
        if not body:
            missing.append(key)
            continue
        entries[key] = {"help": body, "source": "help"}
        default = default_of(body)
        if default:
            entries[key]["default"] = default
    return entries, missing


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--ytdlp", default="yt-dlp", help='command that prints help, e.g. "python -m yt_dlp"')
    parser.add_argument("--write", action="store_true", help="rewrite %s" % OUT.relative_to(ROOT))
    args = parser.parse_args()

    try:
        entries, missing = collect(args.ytdlp)
    except (OSError, subprocess.CalledProcessError) as error:
        sys.exit("could not run `%s --help`: %s" % (args.ytdlp, error))

    for key in missing:
        print("no help text for %s" % key)
    ordered = {key: entries[key] for key in sorted(entries)}
    payload = {"options": ordered}
    rendered = json.dumps(payload, ensure_ascii=False, indent=2) + "\n"

    if not args.write:
        old = OUT.read_text(encoding="utf-8") if OUT.exists() else ""
        print("%d entries, %d missing, %s" % (len(ordered), len(missing), "unchanged" if old == rendered else "differs"))
        return 1 if missing else 0

    OUT.write_text(rendered, encoding="utf-8")
    print("wrote %s: %d entries, %d missing" % (OUT.relative_to(ROOT), len(ordered), len(missing)))
    return 1 if missing else 0


if __name__ == "__main__":
    raise SystemExit(main())
