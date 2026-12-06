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

use encoding_rs::Encoding;

use crate::ytdlp;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigFile {
    /// `portable` | `home` | `user` | `system`
    pub label: String,
    pub path: String,
    /// Options only: comments, blank lines and the `--` prefix noise are dropped.
    pub entries: Vec<String>,
    /// Best effort: `ASCII`, `UTF-8`, `GBK`, `UTF-16LE`… See `decode` for how much to trust `GBK`.
    pub encoding: String,
    /// False for ASCII/UTF-8 files — there is nothing to convert.
    pub convertible: bool,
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

/// yt-dlp's own order (`determine_file_encoding`): a BOM wins, then a `# coding:` line, then the
/// system locale. Matching it exactly matters — a file we call UTF-8 while yt-dlp decodes it as GBK
/// would be the very surprise this card exists to prevent.
///
/// Returns the text, an encoding label and whether the file is already UTF-8. Without a BOM or a
/// declaration the label is a guess: GB18030 decodes a zh-CN Windows file correctly, but a Big5 or
/// Shift_JIS file also "decodes" under it — as noise, with no error to notice. Nothing reliable
/// separates those at config-file size, which is why converting is click-driven, not automatic.
fn decode(bytes: &[u8]) -> (String, &'static str, bool) {
    if let Some((encoding, bom_len)) = encoding_rs::Encoding::for_bom(bytes) {
        let (text, ..) = encoding.decode(&bytes[bom_len..]);
        let utf8 = encoding == encoding_rs::UTF_8;
        return (text.into_owned(), encoding.name(), utf8);
    }
    if let Some(encoding) = declared_encoding(bytes) {
        let (text, ..) = encoding.decode(bytes);
        let utf8 = encoding == encoding_rs::UTF_8;
        return (text.into_owned(), encoding.name(), utf8);
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => {
            let label = if bytes.is_ascii() { "ASCII" } else { "UTF-8" };
            (text.to_owned(), label, true)
        }
        // GB18030 is a superset of GBK and never fails, so a mis-guessed locale can only mangle
        // non-ASCII text — option lines are ASCII, which keeps the listing itself trustworthy.
        Err(_) => {
            let (text, ..) = encoding_rs::GB18030.decode(bytes);
            (text.into_owned(), "GBK", false)
        }
    }
}

fn read_text(path: &Path) -> Option<(String, &'static str, bool)> {
    let bytes = fs::read(path).ok()?;
    Some(decode(&bytes))
}

/// A `# coding: NAME` line, mirrored from yt-dlp's `^(?m)#\s*coding\s*:\s*(\S+)\s*$` as used with
/// `re.match`: only the first line can match, `#` must be column 0, and the keyword is lower-case.
fn declared_encoding(bytes: &[u8]) -> Option<&'static Encoding> {
    // yt-dlp drops NULs before matching, so a UTF-16 file without a BOM still finds its declaration.
    let head: Vec<u8> = bytes.iter().copied().filter(|&byte| byte != 0).collect();
    let end = head.iter().position(|&byte| byte == b'\n').unwrap_or(head.len());
    let line = std::str::from_utf8(&head[..end]).ok()?;

    let (key, value) = line.strip_prefix('#')?.trim_start().split_once(':')?;
    // `# Coding: utf-8` is not a declaration to yt-dlp, so it must not be one to us either.
    if key.trim_end() != "coding" {
        return None;
    }
    // yt-dlp's `(\S+)\s*$` allows no trailing word: `# coding: utf-8 extra` is not a declaration.
    let name = value.trim();
    if name.is_empty() || name.split_whitespace().count() > 1 {
        return None;
    }
    Encoding::for_label(name.as_bytes())
}

fn is_coding_line(line: &str) -> bool {
    line.strip_prefix('#')
        .and_then(|rest| rest.trim_start().split_once(':'))
        .is_some_and(|(key, _)| key.trim_end() == "coding")
}

/// A bare UTF-8 config is unreadable on a zh-CN Windows: yt-dlp falls back to cp936 and dies on the
/// first non-ASCII byte. The declaration is what makes the output portable, and the existing one is
/// replaced rather than duplicated because only the first line counts.
fn with_coding_utf8(text: &str) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let body = match text.split_once('\n') {
        Some((first, rest)) if is_coding_line(first) => rest,
        _ => text,
    };
    format!("# coding: utf-8{eol}{body}")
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
fn config_file(label: String, path: String) -> ConfigFile {
    match read_text(Path::new(&path)) {
        Some((text, encoding, convertible)) => ConfigFile {
            entries: parse_entries(&text),
            encoding: encoding.to_string(),
            convertible,
            label,
            path,
        },
        None => ConfigFile {
            entries: Vec::new(),
            encoding: "unknown".to_string(),
            convertible: false,
            label,
            path,
        },
    }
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
    ConfigStatus {
        files: list_files(exe.as_deref()),
        exe: exe.map(|path| path.display().to_string()),
    }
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

/// Rewrite one listed config as UTF-8, keeping the original bytes in `<name>.gbk.bak`.
///
/// Click-driven on purpose — see `decode`: the source encoding of a short file cannot be verified,
/// so this must never run unattended. The path is checked against the current listing, which keeps
/// the command from being steered at an arbitrary file.
#[tauri::command]
pub fn ytdlp_config_to_utf8(path: String) -> Result<ConfigStatus, String> {
    let exe = ytdlp::find_tool("yt-dlp");
    let mut files = list_files(exe.as_deref());

    let listed = files
        .iter()
        .find(|file| file.path == path)
        .ok_or_else(|| format!("not a listed config file: {path}"))?;
    if !listed.convertible {
        return Err(format!("{path} is already UTF-8"));
    }
    let label = listed.label.clone();

    let target = PathBuf::from(&path);
    let bytes = fs::read(&target).map_err(|err| format!("{path}: {err}"))?;
    let (text, ..) = decode(&bytes);

    let backup = PathBuf::from(format!("{path}.gbk.bak"));
    if backup.exists() {
        return Err(format!("{} already exists", backup.display()));
    }
    fs::copy(&target, &backup).map_err(|err| format!("{}: {err}", backup.display()))?;
    // `decode` dropped any BOM; the declaration line is what lets yt-dlp read it back as UTF-8.
    fs::write(&target, with_coding_utf8(&text).as_bytes())
        .map_err(|err| format!("{path}: {err}"))?;

    if let Some(index) = files.iter().position(|file| file.path == path) {
        files[index] = config_file(label, path.clone());
    }

    Ok(ConfigStatus {
        files,
        exe: exe.map(|path| path.display().to_string()),
    })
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
    }

    #[test]
    fn bom_beats_declaration() {
        let (text, encoding, convertible) = decode(b"\xEF\xBB\xBF# coding: gbk\n--no-mtime\n");
        assert_eq!(encoding, "UTF-8");
        assert!(!convertible);
        assert!(text.starts_with("# coding: gbk"));
    }

    #[test]
    fn declaration_beats_the_locale_guess() {
        let raw = gbk("# 中文注释\n--no-mtime\n");
        assert_eq!(decode(&raw).1, "GBK");
        assert!(decode(&raw).2);

        let mut declared = b"# coding: utf-8\n".to_vec();
        declared.extend_from_slice(&raw);
        let (text, encoding, convertible) = decode(&declared);
        assert_eq!(encoding, "UTF-8");
        assert!(!convertible);
        assert!(text.contains("中文注释"));
    }

    #[test]
    fn conversion_declares_utf8_once() {
        assert_eq!(with_coding_utf8("--no-mtime\n"), "# coding: utf-8\n--no-mtime\n");
        assert_eq!(with_coding_utf8("# coding: gbk\n-x\n"), "# coding: utf-8\n-x\n");
        assert_eq!(
            with_coding_utf8("-x\r\n-mm\r\n"),
            "# coding: utf-8\r\n-x\r\n-mm\r\n",
        );
    }
}
