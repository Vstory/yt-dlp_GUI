#!/usr/bin/env python3
"""Extracts every `-o` template field from yt-dlp's README into `src/shared/templateFields.json`.

The option panel shows one clickable chip per field, so the list has to be complete and spell the
names exactly. Both live in yt-dlp's README: the output-template fields under "The available fields
are:", the per-format fields (height, vcodec, resolution…) under "The following numeric meta fields
can be used with comparisons". The same fields are legal in `-o`, which is why both sets are merged
here.

Categories are assigned by hand below, because regex guessing puts `duration` next to `duration`'s
friends but `chapter` next to `chapter`'s, and the panel's nine drawers are a judgement call. A field
the README grows later lands in no drawer; the script then refuses to write and names it, so the
drawer list stays a decision instead of a silent default.

Not wired into CI: it reads the README from the network, and upstream edits it whenever it likes —
a check that turns red for reasons outside this repo is worse than none. Run it when bumping yt-dlp.

    scripts/extract-template-fields.py                  # report what would change
    scripts/extract-template-fields.py --write           # rewrite src/shared/templateFields.json
    scripts/extract-template-fields.py --readme ytrm.md  # use a local copy instead of the network
"""

import argparse
import json
import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "src" / "shared" / "templateFields.json"
README_URL = "https://raw.githubusercontent.com/yt-dlp/yt-dlp/master/README.md"

TEMPLATE_START = "The available fields are:"
FORMAT_START = "The following numeric meta fields can be used with comparisons"

# ` - `id` (string): Video identifier` and the format section's ` - `height`: Height of the video`.
FIELD = re.compile(r"^ - `([A-Za-z0-9_]+)`(?: \(([a-z]+)\))?: (.*)$")

CATEGORIES = ["ident", "title", "uploader", "time", "playlist", "media", "music", "extra", "table"]

DRAWER = {
    "ident": [
        "id", "display_id", "webpage_url", "webpage_url_basename", "webpage_url_domain",
        "original_url", "extractor", "extractor_key", "filename", "filepath", "urls",
    ],
    "title": ["title", "fulltitle", "alt_title", "description"],
    "uploader": [
        "uploader", "uploader_id", "uploader_url", "channel", "channel_id", "channel_url",
        "channel_follower_count", "channel_is_verified", "creator", "creators", "cast",
    ],
    "time": [
        "upload_date", "timestamp", "release_date", "release_timestamp", "release_year",
        "modified_date", "modified_timestamp", "duration", "duration_string", "epoch",
    ],
    "playlist": [
        "playlist", "playlist_id", "playlist_title", "playlist_count", "playlist_index",
        "playlist_autonumber", "playlist_uploader", "playlist_uploader_id", "playlist_channel",
        "playlist_channel_id", "playlist_webpage_url", "n_entries", "autonumber", "video_autonumber",
    ],
    "media": [
        "resolution", "height", "width", "fps", "vcodec", "acodec", "format_id", "format",
        "format_note", "ext", "container", "dynamic_range", "aspect_ratio", "stretched_ratio",
        "tbr", "abr", "vbr", "asr", "audio_channels", "filesize", "filesize_approx", "url",
        "protocol", "language",
    ],
    "music": [
        "artist", "artists", "album", "album_type", "album_artist", "album_artists", "track",
        "track_number", "track_id", "disc_number", "genre", "genres", "composer", "composers",
    ],
    "extra": [
        "categories", "category", "tags", "chapter", "chapter_number", "chapter_id", "location",
        "license", "age_limit", "live_status", "is_live", "was_live", "playable_in_embed",
        "availability", "media_type", "start_time", "end_time", "view_count",
        "concurrent_view_count", "like_count", "dislike_count", "repost_count", "average_rating",
        "comment_count", "save_count", "series", "series_id", "season", "season_number",
        "season_id", "episode", "episode_number", "episode_id", "section_title", "section_number",
        "section_start", "section_end", "category_names", "name", "type",
    ],
    "table": [
        "formats_table", "thumbnails_table", "subtitles_table", "automatic_captions_table",
    ],
}


def read_readme(local: Path | None) -> str:
    if local:
        return local.read_text(encoding="utf-8")
    with urllib.request.urlopen(README_URL, timeout=60) as response:
        return response.read().decode("utf-8")


def block_from(lines: list[str], start: int, end: int) -> list[tuple[str, str | None, str]]:
    """Every ` - `name`` line between two anchors.

    The template section is not one list: it breaks into "chapter/section", "episode of a series",
    "track of an album" sub-blocks with prose in between, and the plain fields continue after them.
    So prose inside the range is skipped rather than treated as the end.
    """
    out = []
    for line in lines[start + 1:end]:
        match = FIELD.match(line)
        if match:
            out.append((match.group(1), match.group(2), match.group(3)))
    return out


def parse(text: str) -> dict:
    lines = text.expandtabs().splitlines()
    template_at = next((i for i, l in enumerate(lines) if TEMPLATE_START in l), -1)
    format_at = next((i for i, l in enumerate(lines) if FORMAT_START in l), -1)
    if template_at < 0 or format_at < 0:
        sys.exit("README layout changed: the template or format field list was not found")
    # The template list ends where the examples heading starts; the format list is one unbroken run.
    template_end = next(
        (i for i, l in enumerate(lines) if i > template_at and l.strip().startswith("#### ")),
        len(lines),
    )
    # The format fields come in two runs — numeric ones, a sentence, then string ones — and the note
    # under them closes the section.
    line_end = next(
        (i for i, l in enumerate(lines) if i > format_at and l.strip().startswith("**Note**")),
        format_at + 120,
    )

    found = {}
    for name, kind, desc in (
        block_from(lines, template_at, template_end) + block_from(lines, format_at, line_end)
    ):
        # The format list repeats a few names; the template list's type is the authoritative one.
        found.setdefault(name, (kind or "numeric", desc))

    place = {name: category for category, names in DRAWER.items() for name in names}
    stray = sorted(set(found) - set(place))
    missing = sorted(set(place) - set(found))
    if stray:
        sys.exit(f"README has fields with no drawer: {', '.join(stray)}\nAdd them to DRAWER.")
    if missing:
        sys.exit(f"DRAWER names fields the README no longer has: {', '.join(missing)}")

    ordered = {}
    for category in CATEGORIES:
        for name in DRAWER[category]:
            kind, _desc = found[name]
            ordered[name] = {"type": kind, "category": category}
    return {"count": len(ordered), "categories": CATEGORIES, "fields": ordered}


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--write", action="store_true", help="rewrite the shared JSON")
    parser.add_argument("--readme", type=Path, help="read a local README instead of fetching")
    args = parser.parse_args()

    data = parse(read_readme(args.readme))
    rendered = json.dumps(data, indent=2, ensure_ascii=False) + "\n"

    if args.write:
        OUT.write_text(rendered, encoding="utf-8")
        print(f"wrote {OUT.relative_to(ROOT)}: {data['count']} fields")
        return

    if OUT.exists() and OUT.read_text(encoding="utf-8") == rendered:
        print(f"up to date: {data['count']} fields")
        return
    print(f"{OUT.relative_to(ROOT)} is stale: {data['count']} fields now. Re-run with --write.")
    sys.exit(1)


if __name__ == "__main__":
    main()
