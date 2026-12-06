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

/// yt-dlp decodes a config by BOM, then by the system locale (GBK on zh-CN Windows), then by UTF-8.
/// Reading strictly as UTF-8 is what used to make a GBK config vanish from this list entirely.
///
/// Returns the text, an encoding label and whether the file is already UTF-8. The label is only a
/// guess for non-UTF-8 bytes: GB18030 decodes a zh-CN Windows file correctly, but a Big5 or
/// Shift_JIS file also "decodes" under it — as noise, with no error to notice. Nothing reliable
/// separates those at config-file size, which is why converting is click-driven, not automatic.
fn decode(bytes: &[u8]) -> (String, &'static str, bool) {
    if let Some((encoding, bom_len)) = encoding_rs::Encoding::for_bom(bytes) {
        let (text, ..) = encoding.decode(&bytes[bom_len..]);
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
    // `decode` already dropped any BOM, so this writes plain UTF-8.
    fs::write(&target, text.as_bytes()).map_err(|err| format!("{path}: {err}"))?;

    if let Some(index) = files.iter().position(|file| file.path == path) {
        files[index] = config_file(label, path.clone());
    }

    Ok(ConfigStatus {
        files,
        exe: exe.map(|path| path.display().to_string()),
    })
}
