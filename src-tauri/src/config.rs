//! Which yt-dlp config files apply to a run. We never pass `--ignore-config`, so whatever these
//! files say is what yt-dlp actually does — the UI lists them so that behaviour is never a surprise.
//!
//! The authoritative answer comes from the binary itself (`--verbose` names every file it loaded).
//! Re-implementing its lookup order is only the fallback: the real order depends on build flavour,
//! portable layout and platform, and guessing it wrong is exactly how a config next to the exe goes
//! unnoticed.

use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

use encoding_rs::Encoding;

use crate::ytdlp;

#[derive(Debug, Serialize)]
pub struct ConfigFile {
    /// `portable` | `home` | `user` | `system`
    pub label: String,
    pub path: String,
    /// Options only: comments, blank lines and the `--` prefix noise are dropped.
    pub entries: Vec<String>,
    /// Best effort: `ASCII`, `UTF-8`, `GBK`, `UTF-16LE`… See `inspect` for how much to trust `GBK`.
    pub encoding: String,
    /// Rewritten to UTF-8 by this load; the original bytes are in `<path>.bak`.
    pub converted: bool,
    /// A rewrite was needed but failed, so yt-dlp will still misread the file.
    pub problem: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigStatus {
    /// The `yt-dlp` we actually invoke. Shown in the UI so a config sitting next to it can be
    /// checked by eye — a shim or PATH copy is a different directory from the real binary.
    pub exe: Option<String>,
    pub files: Vec<ConfigFile>,
}

/// Enough to see what a file does without turning the card into a wall of text.
const MAX_ENTRIES: usize = 60;

/// Why a file has to be rewritten before yt-dlp reads it the way we do.
enum Fix {
    /// Valid UTF-8 that nothing declares — a zh-CN Windows decodes it as cp936 and dies on the first
    /// non-ASCII byte (yt-dlp#840). Only a first line has to be added.
    Declaration,
    /// Not UTF-8 at all, so the whole file is rewritten from the guessed codec's text.
    Transcode,
}

/// What yt-dlp will make of these bytes, mirroring its `determine_file_encoding`: a BOM wins, then a
/// `# coding:` line, then the system locale.
///
/// The last resort label is a guess: GB18030 decodes a zh-CN Windows file correctly, but a Big5 or
/// Shift_JIS file also "decodes" under it — as noise, with no error to notice, and nothing reliable
/// separates those at config-file size. It is rewritten anyway, because the alternative is worse: an
/// undeclared UTF-8 config *crashes* yt-dlp on a Chinese Windows, and the original bytes stay next
/// to it as `<path>.bak`.
fn inspect(bytes: &[u8]) -> (String, &'static str, Option<Fix>) {
    // A BOM beats every declaration and yt-dlp skips those bytes, so the file already behaves.
    if let Some((encoding, bom_len)) = Encoding::for_bom(bytes) {
        let (text, ..) = encoding.decode(&bytes[bom_len..]);
        return (text.into_owned(), encoding.name(), None);
    }
    if let Some(encoding) = declared_encoding(bytes) {
        let (text, ..) = encoding.decode(bytes);
        if encoding == encoding_rs::UTF_8 {
            return (text.into_owned(), "UTF-8", None);
        }
        // Declared as something else: rewrite so that the declaration and the bytes agree on UTF-8.
        return (text.into_owned(), encoding.name(), Some(Fix::Transcode));
    }
    match std::str::from_utf8(bytes) {
        // Option lines are ASCII, and ASCII reads the same under every legacy codec.
        Ok(text) if bytes.is_ascii() => (text.to_owned(), "ASCII", None),
        Ok(text) => (text.to_owned(), "UTF-8", Some(Fix::Declaration)),
        Err(_) => {
            let (text, ..) = encoding_rs::GB18030.decode(bytes);
            (text.into_owned(), "GBK", Some(Fix::Transcode))
        }
    }
}

/// The declared codec name, mirrored from yt-dlp's PREAMBLES:
/// `^#(?:\s+-\*-)?\s*coding\s*:\s*(\S+)(?:\s+-\*-)?\s*$` applied with `re.match`, so only the first
/// line can match, `#` must be column 0, and `-*-` wrapping is optional.
///
/// One shared parser keeps the two users in sync: reading the declaration and deciding whether a
/// first line is one we may replace.
fn declared_name(line: &str) -> Option<&str> {
    let rest = line.strip_prefix('#')?.trim_start();
    let rest = rest.strip_prefix("-*-").map_or(rest, str::trim_start);
    let (key, value) = rest.split_once(':')?;
    // `# Coding: utf-8` is not a declaration to yt-dlp, so it must not be one to us either.
    if key.trim_end() != "coding" {
        return None;
    }
    let name = value.trim();
    let name = name.strip_suffix("-*-").map_or(name, str::trim_end);
    // yt-dlp's `(\S+)\s*$` allows no trailing word: `# coding: utf-8 extra` is not a declaration.
    if name.is_empty() || name.split_whitespace().count() > 1 {
        return None;
    }
    Some(name)
}

fn declared_encoding(bytes: &[u8]) -> Option<&'static Encoding> {
    // yt-dlp drops NULs before matching, so a UTF-16 file without a BOM still finds its declaration.
    let head: Vec<u8> = bytes.iter().copied().filter(|&byte| byte != 0).collect();
    let end = head.iter().position(|&byte| byte == b'\n').unwrap_or(head.len());
    let line = std::str::from_utf8(&head[..end]).ok()?;
    Encoding::for_label(declared_name(line)?.as_bytes())
}

fn is_coding_line(line: &str) -> bool {
    declared_name(line).is_some()
}

/// A bare UTF-8 config is unreadable on a zh-CN Windows: yt-dlp falls back to cp936 and dies on the
/// first non-ASCII byte. The declaration is what makes the output portable, and the existing one is
/// replaced rather than duplicated because only the first line counts.
///
/// No BOM on top of it: yt-dlp's docs require nothing before the declaration "even spaces or BOM",
/// and a BOM would outrank the very line we just wrote.
/// The first line is replaced when it is already a declaration for some other codec, but only there:
/// a `# coding:` line further down is a plain comment to yt-dlp, so the caller must strip it itself
/// before joining several files.
fn strip_coding_line(text: &str) -> &str {
    let text = text.trim_start_matches('\u{feff}');
    match text.split_once('\n') {
        Some((first, rest)) if is_coding_line(first) => rest,
        _ => text,
    }
}

fn with_coding_utf8(text: &str) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    format!("# coding: utf-8{eol}{}", strip_coding_line(text))
}

fn parse_entries(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .take(MAX_ENTRIES)
        .collect()
}

/// An unreadable file still belongs in the list: yt-dlp will load it, and hiding it is the very
/// failure this module exists to prevent.
///
/// Reading is the moment a file is normalised, because that is the only moment we are guaranteed to
/// look at it before a download runs.
fn config_file(label: String, path: String) -> ConfigFile {
    let target = Path::new(&path);
    let Ok(bytes) = fs::read(target) else {
        return ConfigFile {
            entries: Vec::new(),
            encoding: "unknown".to_string(),
            converted: false,
            problem: None,
            label,
            path,
        };
    };

    let (text, encoding, fix) = inspect(&bytes);
    if fix.is_none() {
        return ConfigFile {
            entries: parse_entries(&text),
            encoding: encoding.to_string(),
            converted: false,
            problem: None,
            label,
            path,
        };
    }

    let rewritten = with_coding_utf8(&text);
    match write_keeping_original(target, rewritten.as_bytes()) {
        Ok(()) => ConfigFile {
            entries: parse_entries(&rewritten),
            encoding: "UTF-8".to_string(),
            converted: true,
            problem: None,
            label,
            path,
        },
        // Reporting it beats hiding it: without the declaration yt-dlp reads the file as cp936.
        Err(err) => ConfigFile {
            entries: parse_entries(&text),
            encoding: encoding.to_string(),
            converted: false,
            problem: Some(err),
            label,
            path,
        },
    }
}

/// The `.bak` is written once and never refreshed, so it stays the pre-conversion original even if
/// the file is normalised again later.
fn write_keeping_original(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let backup = PathBuf::from(format!("{}.bak", target.display()));
    if !backup.exists() {
        fs::copy(target, &backup).map_err(|err| format!("{}: {err}", backup.display()))?;
    }
    fs::write(target, bytes).map_err(|err| format!("{}: {err}", target.display()))
}

fn normalize_label(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "portable" => "portable",
        "home" => "home",
        "system" => "system",
        _ => "user",
    }
}

/// yt-dlp names the files it loads when asked to be verbose:
/// `[debug] Portable config "C:\…\yt-dlp.conf": ['-f', 'bv*']`.
/// Anything we cannot parse simply yields nothing, and the caller falls back to the lookup order.
///
/// Nothing listens on port 1, so the probe fails in milliseconds — but only after yt-dlp has parsed
/// its arguments, which is the one moment it reports every config file it loaded. `--version` looks
/// cheaper, yet yt-dlp suppresses verbose on that path (`opts.verbose = False` on SystemExit), so it
/// names no files at all. `--simulate` guarantees nothing is written should the URL ever answer,
/// and the two arguments after it only bound how long a broken proxy in the user's config can stall us.
fn reported(exe: &Path) -> Vec<(String, String)> {
    const PROBE: &str = "http://127.0.0.1:1/";

    let mut cmd = Command::new(exe);
    cmd.args([
        "--verbose",
        "--simulate",
        "--no-warnings",
        "--socket-timeout",
        "2",
        "--retries",
        "0",
        PROBE,
    ]);
    ytdlp::hide_window(&mut cmd);
    let Ok(out) = cmd.output() else {
        return Vec::new();
    };

    let mut text = String::from_utf8_lossy(&out.stderr).into_owned();
    text.push('\n');
    text.push_str(&String::from_utf8_lossy(&out.stdout));

    let marker = " config \"";
    let mut files = Vec::new();
    for line in text.lines() {
        let Some(body) = line.trim().strip_prefix("[debug] ") else {
            continue;
        };
        let Some(at) = body.find(marker) else { continue };
        let rest = &body[at + marker.len()..];
        let Some(end) = rest.find('"') else { continue };
        let path = rest[..end].trim();
        if path.is_empty() {
            continue;
        }
        files.push((normalize_label(&body[..at]).to_string(), path.to_string()));
    }
    files
}

/// yt-dlp's documented lookup order, used only when the binary reports nothing.
fn candidates() -> Vec<(&'static str, PathBuf)> {
    let mut out: Vec<(&'static str, PathBuf)> = Vec::new();

    if let Some(exe) = ytdlp::find_tool("yt-dlp") {
        if let Some(dir) = exe.parent() {
            out.push(("portable", dir.join("yt-dlp.conf")));
            out.push(("portable", dir.join("yt-dlp.conf.txt")));
        }
    }
    // Home config follows the directory yt-dlp runs in; we never pass `-P home:`.
    if let Ok(cwd) = std::env::current_dir() {
        out.push(("home", cwd.join("yt-dlp.conf")));
    }
    if let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) {
        out.push(("user", appdata.join("yt-dlp").join("config")));
        out.push(("user", appdata.join("yt-dlp").join("config.txt")));
        out.push(("user", appdata.join("yt-dlp.conf")));
    }
    if let Some(home) = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
    {
        out.push(("user", home.join(".yt-dlp").join("config")));
        out.push(("user", home.join(".yt-dlp").join("config.txt")));
        out.push(("user", home.join("yt-dlp.conf")));
        out.push(("user", home.join("yt-dlp.conf.txt")));
    }
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from) {
        out.push(("user", xdg.join("yt-dlp").join("config")));
        out.push(("user", xdg.join("yt-dlp.conf")));
    }
    out.push(("system", PathBuf::from("/etc/yt-dlp.conf")));
    out.push(("system", PathBuf::from("/etc").join("yt-dlp").join("config")));

    out
}

#[tauri::command]
pub fn ytdlp_config() -> ConfigStatus {
    let exe = ytdlp::find_tool("yt-dlp");
    let files = list_files(exe.as_deref());
    if let Ok(mut cache) = path_cache().lock() {
        *cache = Some(files.iter().map(|file| file.path.clone()).collect());
    }
    ConfigStatus {
        files,
        exe: exe.map(|path| path.display().to_string()),
    }
}

/// Paths of the configs yt-dlp loads, in load order. Cached because the probe spawns yt-dlp, and
/// `None` until it has run, so "no config files" is not mistaken for "never looked".
fn path_cache() -> &'static Mutex<Option<Vec<String>>> {
    static CACHE: OnceLock<Mutex<Option<Vec<String>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

fn cached_paths() -> Vec<String> {
    if let Ok(cache) = path_cache().lock() {
        if let Some(paths) = cache.as_ref() {
            return paths.clone();
        }
    }
    let paths: Vec<String> = list_files(ytdlp::find_tool("yt-dlp").as_deref())
        .into_iter()
        .map(|file| file.path)
        .collect();
    if let Ok(mut cache) = path_cache().lock() {
        *cache = Some(paths.clone());
    }
    paths
}

/// Joins the configs into one text in load order, so a later file still overrides an earlier one the
/// way yt-dlp expects. Each source's own declaration is dropped first — they are all UTF-8 by now,
/// and only the line we put at the top may count as a declaration.
///
/// Copying text instead of rebuilding the command line is deliberate: quoting, `--alias` expansion
/// and variable references stay inside yt-dlp, where a re-implementation would drift. `None` means
/// nothing readable is left, and the caller must then not pass `--ignore-config` at all.
fn build_overlay(paths: &[String]) -> Option<String> {
    let mut text = String::new();
    for path in paths {
        let Ok(bytes) = fs::read(path) else { continue };
        let (body, ..) = inspect(&bytes);
        let body = strip_coding_line(&body);
        if body.trim().is_empty() {
            continue;
        }
        text.push_str(body);
        if !text.ends_with('\n') {
            text.push('\n');
        }
    }
    if text.trim().is_empty() {
        return None;
    }
    Some(with_coding_utf8(&text))
}

/// Writes the copy yt-dlp is pointed at with `--config-locations`, for one download.
///
/// Regenerated per download rather than cached, because with `--ignore-config` in play this file is
/// the only config that counts: an edit made while the window was open would otherwise be lost.
pub fn write_overlay(task_id: &str) -> Result<Option<PathBuf>, String> {
    let Some(text) = build_overlay(&cached_paths()) else {
        return Ok(None);
    };
    let path = std::env::temp_dir().join(format!("ytdlp-gui-{task_id}.conf"));
    fs::write(&path, text.as_bytes()).map_err(|err| format!("{}: {err}", path.display()))?;
    Ok(Some(path))
}

fn list_files(exe: Option<&Path>) -> Vec<ConfigFile> {
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut files = Vec::new();

    if let Some(exe) = exe {
        for (label, path) in reported(exe) {
            if !seen.insert(PathBuf::from(&path)) {
                continue;
            }
            files.push(config_file(label, path));
        }
    }

    if files.is_empty() {
        for (label, path) in candidates() {
            if !path.is_file() || !seen.insert(path.clone()) {
                continue;
            }
            let file = config_file(label.to_string(), path.display().to_string());
            // `--ignore-config` inside a file stops every lower tier from loading.
            let stops = file.entries.iter().any(|entry| {
                entry == "--ignore-config"
                    || entry == "--no-config"
                    || entry.starts_with("--ignore-config ")
            });
            files.push(file);
            if stops {
                break;
            }
        }
    }

    files
}

/// Retry hook for a file the automatic pass could not rewrite — read-only, locked, no permission.
///
/// The path is checked against the current listing, which keeps the command from being pointed at
/// an arbitrary file.
#[tauri::command]
pub fn ytdlp_config_to_utf8(path: String) -> Result<ConfigStatus, String> {
    let listed = ytdlp_config();
    if !listed.files.iter().any(|file| file.path == path) {
        return Err(format!("not a listed config file: {path}"));
    }

    let target = PathBuf::from(&path);
    let bytes = fs::read(&target).map_err(|err| format!("{path}: {err}"))?;
    let (text, _, fix) = inspect(&bytes);
    if fix.is_none() {
        return Err(format!("{path} is already UTF-8"));
    }
    write_keeping_original(&target, with_coding_utf8(&text).as_bytes())?;
    Ok(ytdlp_config())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gbk(text: &str) -> Vec<u8> {
        encoding_rs::GB18030.encode(text).0.into_owned()
    }

    fn declared(bytes: &[u8]) -> Option<&'static Encoding> {
        declared_encoding(bytes)
    }

    /// Each case is what yt-dlp's `re.match(rb'(?m)^#\s*coding\s*:\s*(\S+)\s*$', data)` accepts.
    #[test]
    fn declaration_is_read_like_yt_dlp() {
        assert_eq!(declared(b"# coding: utf-8\n--no-mtime"), Some(encoding_rs::UTF_8));
        assert_eq!(declared(b"#coding:utf-8\n"), Some(encoding_rs::UTF_8));
        assert_eq!(declared(b"#  coding  :  utf-8  \n"), Some(encoding_rs::UTF_8));
        assert_eq!(declared(b"#coding : gbk\r\n"), Some(encoding_rs::GBK));
        assert_eq!(declared(b"# coding: cp950\n"), Some(encoding_rs::BIG5));
        // `(\S+)` takes no trailing word, so this is not a declaration.
        assert_eq!(declared(b"# coding: utf-8 extra\n"), None);
        // Case-sensitive, and `#` must be the first byte on the first line.
        assert_eq!(declared(b"# Coding: utf-8\n"), None);
        assert_eq!(declared(b" # coding: utf-8\n"), None);
        assert_eq!(declared(b"--no-mtime\n# coding: utf-8\n"), None);
        // A label no decoder knows is not a declaration we can honour.
        assert_eq!(declared(b"# coding: no-such-codec\n"), None);
        // The `-*-` form is a declaration to yt-dlp too, so a real one must not be left behind when
        // the first line is replaced.
        assert_eq!(declared(b"# -*- coding: cp932 -*-\n"), Some(encoding_rs::SHIFT_JIS));
        assert_eq!(declared(b"# -*- coding: utf-8 -*-\n"), Some(encoding_rs::UTF_8));
    }

    #[test]
    fn bom_beats_declaration() {
        let (text, encoding, fix) = inspect(b"\xEF\xBB\xBF# coding: gbk\n--no-mtime\n");
        assert_eq!(encoding, "UTF-8");
        assert!(fix.is_none());
        assert!(text.starts_with("# coding: gbk"));
    }

    #[test]
    fn declaration_beats_the_locale_guess() {
        let raw = gbk("# 中文注释\n--no-mtime\n");
        assert_eq!(inspect(&raw).1, "GBK");
        assert!(matches!(inspect(&raw).2, Some(Fix::Transcode)));

        let mut declared = b"# coding: utf-8\n".to_vec();
        declared.extend_from_slice(&raw);
        let (text, encoding, fix) = inspect(&declared);
        assert_eq!(encoding, "UTF-8");
        assert!(fix.is_none());
        assert!(text.contains("中文注释"));
    }

    /// The case a click-driven flow used to miss: the bytes are already UTF-8, so nothing looked
    /// wrong, yet yt-dlp decodes this file as cp936 and raises UnicodeDecodeError (yt-dlp#840).
    #[test]
    fn undeclared_utf8_gets_a_declaration() {
        let (text, encoding, fix) = inspect("# 中文注释\n--no-mtime\n".as_bytes());
        assert_eq!(encoding, "UTF-8");
        assert!(matches!(fix, Some(Fix::Declaration)));
        assert_eq!(
            with_coding_utf8(&text),
            "# coding: utf-8\n# 中文注释\n--no-mtime\n",
        );
    }

    /// ASCII decodes identically under every legacy codec, so the file needs no first line at all.
    #[test]
    fn ascii_is_left_alone() {
        let (_, encoding, fix) = inspect(b"--no-mtime\n-f bv*+ba\n");
        assert_eq!(encoding, "ASCII");
        assert!(fix.is_none());
    }

    #[test]
    fn declared_non_utf8_is_transcoded() {
        let mut raw = b"# coding: gbk\n".to_vec();
        raw.extend_from_slice(&gbk("# 中文\n--no-mtime\n"));
        let (text, encoding, fix) = inspect(&raw);
        assert_eq!(encoding, "GBK");
        assert!(matches!(fix, Some(Fix::Transcode)));
        assert!(text.contains("中文"));
    }

    #[test]
    fn conversion_declares_utf8_once() {
        assert_eq!(with_coding_utf8("--no-mtime\n"), "# coding: utf-8\n--no-mtime\n");
        assert_eq!(with_coding_utf8("# coding: gbk\n-x\n"), "# coding: utf-8\n-x\n");
        assert_eq!(
            with_coding_utf8("-x\r\n-mm\r\n"),
            "# coding: utf-8\r\n-x\r\n-mm\r\n",
        );
        // A leftover BOM must not end up in front of the declaration, which yt-dlp forbids.
        assert_eq!(with_coding_utf8("\u{feff}-x\n"), "# coding: utf-8\n-x\n");
        // The `-*-` form is replaced, not stacked under a new first line.
        assert_eq!(with_coding_utf8("# -*- coding: gbk -*-\n-x\n"), "# coding: utf-8\n-x\n");
    }

    #[test]
    fn overlay_joins_configs_in_load_order() {
        let dir = std::env::temp_dir().join(format!("ytdlp-gui-overlay-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let first = dir.join("a.conf");
        let second = dir.join("b.conf");
        fs::write(&first, gbk("# 中文\n--proxy 127.0.0.1:1080\n")).unwrap();
        fs::write(&second, b"# coding: gbk\n-f bv*+ba\n").unwrap();

        let paths = vec![first.display().to_string(), second.display().to_string()];
        let text = build_overlay(&paths).unwrap();

        assert!(text.starts_with("# coding: utf-8\n"));
        assert!(text.contains("# 中文"));
        assert!(text.contains("--proxy 127.0.0.1:1080"));
        assert!(text.contains("-f bv*+ba"));
        // Every source's own declaration is dropped: only our first line may count as one.
        assert!(!text.contains("# coding: gbk"), "{text}");
        // Load order survives — the later file's options land after the earlier one's.
        assert!(text.find("--proxy").unwrap() < text.find("-f bv*+ba").unwrap());

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn overlay_is_none_without_readable_configs() {
        assert!(build_overlay(&[]).is_none());
        assert!(build_overlay(&["/nonexistent/yt-dlp.conf".to_string()]).is_none());
    }
}
