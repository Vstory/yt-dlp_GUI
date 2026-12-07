//! The panel's rules, re-applied on the way to the file.
//!
//! A value can reach `config_write` without ever passing the panel: a conf left by an older build, a
//! hand edit, an import. The front end refuses what it can see; this is the floor under it, and it
//! speaks in rule names only — the sentence the user reads lives in `src/locales/`.
//!
//! The rules mirror what yt-dlp itself accepts (see §四 of `DESIGN-gui-validate.md`). They are
//! deliberately not stricter: `--audio-quality 128K`, `-N 32` and `--sub-langs en.*` are all legal,
//! and a rule that disagrees with yt-dlp turns a working configuration into a refused write.
//!
//! The sample file `src/shared/validateSamples.json` is asserted by both
//! `src/lib/validate.samples.test.ts` and `src-tauri/tests/option_validate.rs`, so the two
//! implementations cannot drift apart without a red test.

/// The categories in `yt_dlp/postprocessor/sponsorblock.py`, plus its two shorthands: `all`, and
/// `default`, which stands for `all,-filler`.
const SPONSOR_CATEGORIES: [&str; 13] = [
    "sponsor",
    "intro",
    "outro",
    "selfpromo",
    "preview",
    "filler",
    "interaction",
    "music_offtopic",
    "poi_highlight",
    "chapter",
    "hook",
    "all",
    "default",
];

/// The `-P` / `-o` file-type prefixes that may sit in front of a path.
const FILE_TYPES: [&str; 12] = [
    "home",
    "temp",
    "subtitle",
    "thumbnail",
    "description",
    "infojson",
    "link",
    "chapter",
    "pl_video",
    "pl_thumbnail",
    "pl_description",
    "pl_infojson",
];

/// `None` when the value may be written, otherwise the name of the rule it broke.
///
/// An empty value is always allowed: the panel turns it into an absent line, which means "yt-dlp
/// default" rather than "empty string". An unknown rule name falls back to `free` — a typo in the
/// manifest must not lock a setting shut.
pub fn judge(check: Option<&str>, value: &str, windows: bool) -> Option<&'static str> {
    let text = value.trim();
    if text.is_empty() {
        return None;
    }
    // Neither of these is about the value being wrong; they are about the conf being one line and
    // never escaping. `serialize.rs` keeps its own code for them.
    if value.contains('\n') || value.contains('\r') {
        return Some("linebreak");
    }
    if value.contains('"') {
        return Some("quote");
    }

    let (name, arg) = split_rule(check);
    match name {
        "free" => None,
        "enum" => verdict(choices(arg).contains(&text), "enum"),
        "enumlist" => {
            let allowed = choices(arg);
            verdict(every_segment(text, '/', |part| allowed.contains(&part)), "enumlist")
        }
        // `aac>m4a/mov>mp4/mkv`: plain containers, or `source>target` rules, chained with slashes.
        "enumrules" => {
            let allowed = choices(arg);
            verdict(
                every_segment(text, '/', |part| {
                    let mut halves = part.split('>');
                    let from = halves.next().unwrap_or("");
                    match halves.next() {
                        // Anything after a second `>` is ignored, exactly as the panel ignores it.
                        None => allowed.contains(&from),
                        Some(to) => allowed.contains(&from) && allowed.contains(&to),
                    }
                }),
                "enumrules",
            )
        }
        "int" => verdict(number_in_range(text, arg, true), "int"),
        "num" => verdict(number_in_range(text, arg, false), "num"),
        "quality" => verdict(is_quality(text), "quality"),
        "rate" => verdict(is_rate(text), "rate"),
        "retries" => verdict(is_count(text), "retries"),
        "sleep" => verdict(is_sleep(text), "sleep"),
        "proxy" => verdict(is_proxy(text), "proxy"),
        "path" | "template" => path_verdict(text, windows, name),
        "langs" => verdict(text.split(',').all(|part| is_language(part.trim())), "langs"),
        "sponsor" => {
            let known = sponsor_choices(arg);
            verdict(
                every_segment(text, ',', |part| {
                    let bare = part.strip_prefix('-').unwrap_or(part);
                    bare == "all" || known.contains(&bare)
                }),
                "sponsor",
            )
        }
        "runtime" => verdict(is_runtime(text), "runtime"),
        "remote" => verdict(text == "ejs:npm" || text == "ejs:github", "remote"),
        _ => None,
    }
}

fn verdict(ok: bool, rule: &'static str) -> Option<&'static str> {
    if ok {
        None
    } else {
        Some(rule)
    }
}

fn split_rule(check: Option<&str>) -> (&str, &str) {
    match check {
        None => ("free", ""),
        Some(raw) => match raw.split_once(':') {
            Some((name, arg)) => (name, arg),
            None => (raw, ""),
        },
    }
}

fn choices(arg: &str) -> Vec<&str> {
    arg.split('|').filter(|part| !part.is_empty()).collect()
}

/// A bare `sponsor` means "the category list", not "nothing is legal".
fn sponsor_choices(arg: &str) -> Vec<&str> {
    let picked = choices(arg);
    if picked.is_empty() {
        SPONSOR_CATEGORIES.to_vec()
    } else {
        picked
    }
}

fn every_segment(text: &str, sep: char, ok: impl Fn(&str) -> bool) -> bool {
    let mut seen = 0;
    for part in text.split(sep) {
        seen += 1;
        let part = part.trim();
        if part.is_empty() || !ok(part) {
            return false;
        }
    }
    seen > 0
}

fn number_in_range(text: &str, arg: &str, integer_only: bool) -> bool {
    if integer_only && text.contains('.') {
        return false;
    }
    match parse_number(text) {
        Some(value) => {
            let (min, max) = bounds(arg);
            value >= min && value <= max
        }
        None => false,
    }
}

/// `1..inf`, `0..inf` — the manifest never writes a fractional bound, so `f64` is enough.
fn bounds(arg: &str) -> (f64, f64) {
    let mut parts = arg.split("..");
    let min = parts.next().unwrap_or("").parse::<f64>().unwrap_or(0.0);
    let max = match parts.next() {
        None | Some("inf") => f64::INFINITY,
        Some(raw) => raw.parse::<f64>().unwrap_or(f64::INFINITY),
    };
    (min, max)
}

/// Stricter than `str::parse`: `1e5`, `inf` and `1.` are not numbers yt-dlp would take here.
fn parse_number(text: &str) -> Option<f64> {
    let body = text.strip_prefix('-').unwrap_or(text);
    let mut halves = body.splitn(2, '.');
    let whole = halves.next().unwrap_or("");
    if whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if let Some(frac) = halves.next() {
        if frac.is_empty() || !frac.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
    }
    text.parse::<f64>().ok()
}

fn is_unsigned(text: &str) -> bool {
    !text.starts_with('-') && parse_number(text).is_some()
}

/// `0` (best) to `10` (worst), or a bitrate such as `128K`.
fn is_quality(text: &str) -> bool {
    let one_digit = text.len() == 1 && text.chars().all(|c| c.is_ascii_digit());
    one_digit || text == "10" || is_bitrate(text)
}

fn is_bitrate(text: &str) -> bool {
    let (body, unit) = split_unit(text);
    matches!(unit, Some('K' | 'M' | 'G' | 'k' | 'm' | 'g')) && is_unsigned(body)
}

fn split_unit(text: &str) -> (&str, Option<char>) {
    match text.chars().last() {
        Some(last) if last.is_ascii_alphabetic() => (&text[..text.len() - last.len_utf8()], Some(last)),
        _ => (text, None),
    }
}

/// `500K`, `2M`, `50K-2M`.
fn is_rate(text: &str) -> bool {
    let rate_part = |part: &str| {
        let (body, unit) = split_unit(part);
        let unit_ok = match unit {
            None => true,
            Some(c) => matches!(c, 'K' | 'M' | 'G' | 'k' | 'm' | 'g'),
        };
        unit_ok && is_unsigned(body)
    };
    let mut halves = text.splitn(2, '-');
    let first = halves.next().unwrap_or("");
    match halves.next() {
        None => rate_part(first),
        Some(second) => rate_part(first) && rate_part(second),
    }
}

/// A count, or `infinite`.
fn is_count(text: &str) -> bool {
    (!text.is_empty() && text.chars().all(|c| c.is_ascii_digit()))
        || text.eq_ignore_ascii_case("infinite")
}

/// `1`, `exp=1:20`, `linear=1::2`, each optionally behind a `http:`-style prefix.
fn is_sleep(text: &str) -> bool {
    let body = strip_sleep_prefix(text);
    if is_unsigned(body) {
        return true;
    }
    let Some(rest) = strip_prefix_ci(body, "linear").or_else(|| strip_prefix_ci(body, "exp")) else {
        return false;
    };
    let Some(rest) = rest.strip_prefix('=') else {
        return false;
    };
    let mut parts = rest.split(':');
    if !is_unsigned(parts.next().unwrap_or("")) {
        return false;
    }
    let mut extra = 0;
    for part in parts {
        extra += 1;
        if extra > 2 {
            return false;
        }
        // `linear=1::2` leaves the middle bound empty on purpose.
        if !part.is_empty() && !is_unsigned(part) {
            return false;
        }
    }
    true
}

fn strip_sleep_prefix(text: &str) -> &str {
    for prefix in ["http", "fragment", "file_access", "extractor"] {
        if let Some(rest) = strip_prefix_ci(text, prefix) {
            if let Some(rest) = rest.strip_prefix(':') {
                return rest;
            }
        }
    }
    text
}

fn is_proxy(text: &str) -> bool {
    let Some((scheme, rest)) = text.split_once("://") else {
        return false;
    };
    let known = matches!(
        scheme.to_ascii_lowercase().as_str(),
        "http" | "https" | "socks4" | "socks4a" | "socks5" | "socks5h"
    );
    known && !rest.is_empty() && !rest.chars().any(char::is_whitespace)
}

/// A language tag, a regex such as `en.*`, or a `-` prefixed exclusion.
fn is_language(part: &str) -> bool {
    !part.is_empty()
        && part.chars().all(|c| {
            c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '*' | '+' | '?' | '|' | '[' | ']' | '(' | ')' | '\\' | '-')
        })
}

fn is_runtime(text: &str) -> bool {
    let (name, rest) = match text.split_once(':') {
        Some((name, rest)) => (name, Some(rest)),
        None => (text, None),
    };
    matches!(name, "deno" | "node" | "quickjs" | "bun") && rest.map_or(true, |rest| !rest.is_empty())
}

fn path_verdict(text: &str, windows: bool, name: &str) -> Option<&'static str> {
    let rule = if name == "template" { "template" } else { "path" };
    let body = strip_file_type(text);
    // `%(title)s` is syntax rather than a path, so only what sits outside a field can be illegal.
    let body = if name == "template" {
        strip_format_fields(&body)
    } else {
        body.to_string()
    };

    // A NUL byte truncates the value in the conf on every platform.
    if body.contains('\0') {
        return Some(rule);
    }
    if !windows {
        return None;
    }
    if body
        .chars()
        .any(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
    {
        return Some(rule);
    }
    // `C:\Downloads` is legal on Windows, so the drive letter is the one colon that is exempt.
    if strip_drive(&body).contains(':') {
        return Some(rule);
    }
    None
}

fn strip_file_type(text: &str) -> &str {
    for kind in FILE_TYPES {
        if let Some(rest) = strip_prefix_ci(text, kind) {
            if let Some(rest) = rest.strip_prefix(':') {
                return rest;
            }
        }
    }
    text
}

fn strip_drive(text: &str) -> &str {
    let bytes = text.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        &text[2..]
    } else {
        text
    }
}

fn strip_format_fields(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '%' && chars.get(i + 1) == Some(&'(') {
            if let Some(offset) = chars[i + 2..].iter().position(|c| *c == ')') {
                let close = i + 2 + offset;
                if chars.get(close + 1).is_some_and(|c| c.is_ascii_alphabetic()) {
                    i = close + 2;
                    continue;
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// Case-insensitive on the prefix only, and never slices a multi-byte character in half.
fn strip_prefix_ci<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    if text.len() > prefix.len()
        && text.is_char_boundary(prefix.len())
        && text[..prefix.len()].eq_ignore_ascii_case(prefix)
    {
        Some(&text[prefix.len()..])
    } else {
        None
    }
}
