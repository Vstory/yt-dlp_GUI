//! The GUI's own yt-dlp config, plus — until the import path lands — the read-only listing of the
//! config files yt-dlp itself would load.
//!
//! The GUI never passes user preferences on the command line any more: it writes `Data/yt-dlp.conf`
//! and runs yt-dlp with `--ignore-config`, so the file it owns is the only one that counts. The
//! user's own configs are read only when importing, and never written.

pub mod encoding;
pub mod import;
pub mod paths;
pub mod serialize;

use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use tauri::Manager;

use self::encoding::{inspect, strip_coding_line, with_coding_utf8};

use crate::ytdlp;

#[derive(Debug, Serialize)]
pub struct ConfigFile {
    /// `portable` | `home` | `user` | `system`
    pub label: String,
    pub path: String,
    /// Options only: comments, blank lines and the `--` prefix noise are dropped.
    pub entries: Vec<String>,
    /// Best effort: `ASCII`, `UTF-8`, `GBK`, `UTF-16LE`… See `encoding::inspect` for how much to
    /// trust `GBK`.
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
fn reported(exe: &Path) -> Vec<(String, String)> {    const PROBE: &str = "http://127.0.0.1:1/";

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

// ── the GUI's own config ────────────────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutView {
    pub conf_path: String,
    pub data_dir: String,
    /// The executable's folder was not writable, so the conf lives in the per-user directory. The UI
    /// has to say so — otherwise `Data/` next to the exe looks like it should exist and never does.
    pub fell_back: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteView {
    pub conf_path: String,
    pub bytes: usize,
}

/// Resolved once: the answer cannot change while the window is open, and every write would
/// otherwise re-probe the filesystem.
fn layout(app: &tauri::AppHandle) -> Result<&'static paths::Layout, String> {
    static CACHE: OnceLock<paths::Layout> = OnceLock::new();
    if let Some(cached) = CACHE.get() {
        return Ok(cached);
    }
    let exe_dir = app.path().executable_dir().ok();
    let fallback = app
        .path()
        .app_config_dir()
        .map_err(|err| format!("E_CONFIG_UNWRITABLE|{err}"))?;
    let resolved = paths::resolve(exe_dir.as_deref(), &fallback)?;
    Ok(CACHE.get_or_init(|| resolved))
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let Some(dir) = path.parent() else {
        return Err(format!("E_CONFIG_UNWRITABLE|{}", path.display()));
    };
    fs::create_dir_all(dir).map_err(|err| format!("E_CONFIG_UNWRITABLE|{err}"))?;

    // Same directory as the target: a rename across volumes is a copy plus a delete, which is not
    // atomic, and a half-written config is exactly what must never be left behind.
    let mut temporary =
        tempfile::NamedTempFile::new_in(dir).map_err(|err| format!("E_CONFIG_UNWRITABLE|{err}"))?;
    temporary
        .write_all(bytes)
        .map_err(|err| format!("E_CONFIG_UNWRITABLE|{err}"))?;
    temporary
        .as_file_mut()
        .sync_all()
        .map_err(|err| format!("E_CONFIG_UNWRITABLE|{err}"))?;
    temporary
        .persist(path)
        .map_err(|err| format!("E_CONFIG_UNWRITABLE|{}", err.error))?;
    Ok(())
}

#[tauri::command]
pub fn config_paths(app: tauri::AppHandle) -> Result<LayoutView, String> {
    let current = layout(&app)?;
    Ok(LayoutView {
        conf_path: current.conf.display().to_string(),
        data_dir: current.data_dir.display().to_string(),
        fell_back: current.fell_back,
    })
}

/// Rewrites the whole file from the GUI's option map. There is no merge: the map is the only source,
/// so a line that disappears from the map disappears from the file.
#[tauri::command]
pub fn config_write(
    app: tauri::AppHandle,
    options: serde_json::Value,
) -> Result<WriteView, String> {
    let current = layout(&app)?;
    let object = options
        .as_object()
        .ok_or_else(|| "E_CONFIG_BAD_VALUE|options".to_string())?;
    let text = serialize::render(object)?;
    write_atomic(&current.conf, text.as_bytes())?;
    Ok(WriteView {
        conf_path: current.conf.display().to_string(),
        bytes: text.len(),
    })
}

/// Reads every config yt-dlp would load and reports what it holds. Importing is a one-way snapshot
/// into the GUI's settings, so nothing is written — not even the encoding fix the old flow applied.
#[tauri::command]
pub fn config_import() -> Result<import::Preview, String> {
    import::preview()
}

#[cfg(test)]
mod tests {
    use super::*;
    use encoding_rs::GB18030;

    fn gbk(text: &str) -> Vec<u8> {
        GB18030.encode(text).0.into_owned()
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
