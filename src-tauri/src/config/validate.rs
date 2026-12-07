//! The panel's rules, re-applied on the way to the file.
//!
//! A value can reach `config_write` without ever passing the panel: a conf left by an older build, a
//! hand edit, an import. The front end refuses what it can see; this is the floor under it, and it
//! speaks in rule names only — the sentence the user reads lives in `src/locales/`.
//!
//! Eight of the rules are pure shape and live as data in `src/shared/validatePatterns.json`, the same
//! file `src/lib/validate.ts` compiles: a pattern has one spelling, so it cannot drift. What is left
//! here is what no regular expression expresses — comparing a number against a range, splitting a
//! list and checking each member, or deciding what a path may contain on this platform.
//!
//! `src/shared/validateSamples.json` is asserted by both sides (`option_validate.rs` here,
//! `validate.samples.test.ts` there), which is what pins the doubled half.

use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

const PATTERNS_JSON: &str = include_str!("../../../src/shared/validatePatterns.json");

/// The rules that are nothing but a pattern, in the order the JSON lists them.
const PATTERN_RULES: [&str; 8] = [
    "quality",
    "rate",
    "retries",
    "sleep",
    "proxy",
    "langs",
    "runtime",
    "remote",
];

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

#[derive(Deserialize)]
struct Shape {
    pattern: String,
    #[serde(default)]
    flags: String,
    /// Compare each separated part on its own (`--sub-langs en,ja`) instead of the whole value.
    #[serde(default)]
    split: Option<String>,
}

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
        "path" | "template" => path_verdict(text, windows, name),
        "sponsor" => {
            let known = sponsor_choices(arg);
            verdict(
                every_segment(text, ',', |part| {
                    let bare = part.strip_prefix('-').unwrap_or(part);
                    known.contains(&bare)
                }),
                "sponsor",
            )
        }
        other => match pattern_rule(other) {
            Some(rule) => verdict(matches(rule, text), rule),
            None => None,
        },
    }
}

fn verdict(ok: bool, rule: &'static str) -> Option<&'static str> {
    if ok {
        None
    } else {
        Some(rule)
    }
}

/// Maps a runtime name back to a `'static` one, which is what the caller needs to return.
fn pattern_rule(name: &str) -> Option<&'static str> {
    PATTERN_RULES.iter().copied().find(|known| *known == name)
}

fn patterns() -> &'static HashMap<String, (Regex, Option<String>)> {
    static TABLE: OnceLock<HashMap<String, (Regex, Option<String>)>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let declared: HashMap<String, Shape> =
            serde_json::from_str(PATTERNS_JSON).expect("validatePatterns.json is valid");
        declared
            .into_iter()
            .map(|(name, shape)| {
                // `regex` has no flags argument, so the one flag the file uses goes inline.
                let source = if shape.flags.contains('i') {
                    format!("(?i){}", shape.pattern)
                } else {
                    shape.pattern
                };
                let compiled = Regex::new(&source).expect("a declared pattern compiles");
                (name, (compiled, shape.split))
            })
            .collect()
    })
}

/// A rule with no declaration is free, which is what the panel does too.
fn matches(name: &'static str, text: &str) -> bool {
    let Some((pattern, split)) = patterns().get(name) else {
        return true;
    };
    match split {
        None => pattern.is_match(text),
        Some(separator) => text
            .split(separator.as_str())
            .all(|part| !part.trim().is_empty() && pattern.is_match(part.trim())),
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

fn path_verdict(text: &str, windows: bool, name: &str) -> Option<&'static str> {
    let rule = if name == "template" { "template" } else { "path" };
    let body = strip_file_type(text);
    // `%(title)s` is syntax rather than a path, so only what sits outside a field can be illegal.
    let body = if name == "template" {
        strip_format_fields(body)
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
