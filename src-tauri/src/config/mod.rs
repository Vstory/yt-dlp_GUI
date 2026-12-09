//! The GUI's own yt-dlp config, plus the read-only listing of the files yt-dlp itself would load.
//!
//! The GUI never passes user preferences on the command line any more: it writes
//! `Data/Config/yt-dlp.conf` and runs yt-dlp with `--ignore-config`, so the file it owns is the only
//! one that counts. The user's own configs are read only when importing, and never written.

pub mod encoding;
pub mod import;
pub mod paths;
pub mod serialize;
pub mod validate;

use serde::Serialize;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use tauri::Manager;

use crate::ytdlp;

/// Scratch files the app writes and deletes itself; nothing outside `Data/Cache` is ever touched.
const CACHE_DIR: &str = "Cache";
/// Prefix `clear_probe_cache` recognises. Shared with the fetch that creates them.
pub const PROBE_PREFIX: &str = "probe-";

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

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LayoutView {
    pub conf_path: String,
    pub data_dir: String,
    /// The executable's folder was not writable, so the conf lives in the per-user directory. The UI
    /// has to say so — otherwise `Data/` next to the exe looks like it should exist and never does.
    pub fell_back: bool,
    /// Only set when the install folder lost the probe; names the path and the failing step so the
    /// UI can show something the user can act on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_reason: Option<ProbeFailureView>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProbeFailureView {
    pub path: String,
    /// `paths::Stage::code()` — an identifier, translated on the frontend.
    pub stage: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os_error: Option<i32>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriteView {
    pub conf_path: String,
    pub bytes: usize,
}

/// Resolved once: the answer cannot change while the window is open, and every write would
/// otherwise re-probe the filesystem.
static CACHE: OnceLock<paths::Layout> = OnceLock::new();

pub(crate) fn layout(app: &tauri::AppHandle) -> Result<&'static paths::Layout, String> {
    if let Some(cached) = CACHE.get() {
        return Ok(cached);
    }
    // `PathResolver::executable_dir()` came back `Err` on a real install — the exact case this whole
    // resolution exists for — so the std call gets first say and Tauri is only the fallback.
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .or_else(|| app.path().executable_dir().ok());
    let per_user = app
        .path()
        .app_local_data_dir()
        .map_err(|err| format!("E_CONFIG_UNWRITABLE|{err}"))?;
    let resolved = paths::resolve(exe_dir.as_deref(), &per_user)?;
    // Earlier releases kept the conf under roaming while the logs sat here; that split is gone, so a
    // conf left behind there is adopted once rather than looking like a settings reset.
    let legacy = app.path().app_config_dir().ok();
    adopt_previous(&resolved, &per_user, legacy.as_deref());
    Ok(CACHE.get_or_init(|| resolved))
}

/// Adopts a conf from an earlier run's folder into the one this run resolved, once. `Data/` under
/// the install folder and `Data/` under per-user are the two sides of a portable install starting up
/// after the folder became writable, or the reverse; the flat `Data/yt-dlp.conf` of alpha.16 and
/// earlier is the third source.
fn adopt_previous(resolved: &paths::Layout, per_user: &Path, legacy: Option<&Path>) {
    if resolved.conf.exists() {
        return;
    }
    let Some(dir) = resolved.conf.parent() else {
        return;
    };
    // The probe proved `Data/` writable, not `Data/Config/` existing.
    if fs::create_dir_all(dir).is_err() {
        return;
    }
    let source = [Some(per_user), legacy]
        .into_iter()
        .flatten()
        .flat_map(|root| [paths::conf_path_under(root), paths::flat_conf_under(root)])
        .find(|path| path != &resolved.conf && path.exists());
    if let Some(source) = source {
        // Same volume almost always, and a rename leaves no second copy behind for the user to
        // wonder about. Install folder → per-user is the one cross-volume case; that falls back to
        // a copy, and the old file staying where it was is harmless — nothing reads it any more.
        if fs::rename(&source, &resolved.conf).is_err() {
            let _ = fs::copy(&source, &resolved.conf);
        }
    }
}

/// `None` when neither the install folder nor the per-user location took a probe file; the app
/// then runs without file logging.
pub fn logs_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    layout(app).ok()?.logs_dir.clone()
}

/// For commands that run after `setup` and have no `AppHandle` of their own. Resolving is done once,
/// so this costs a `OnceLock` read.
pub fn data_dir() -> Option<PathBuf> {
    CACHE.get().map(|layout| layout.data_dir.clone())
}

/// Scratch space for a single fetch: the `-J` dump the plan is computed from. Kept under `Data/`
/// rather than the system temp folder so everything this app leaves behind sits in one place a
/// user can point at — and so a leftover file is something `clear_probe_cache` can find.
pub fn cache_dir() -> Option<PathBuf> {
    let dir = data_dir()?.join(CACHE_DIR);
    match fs::create_dir_all(&dir) {
        Ok(()) => Some(dir),
        Err(err) => {
            log::warn!(target: "paths", "cache dir unavailable: {err}");
            None
        }
    }
}

/// Dumps outlive their fetch only when the app was killed mid-read. Deleting them at startup keeps
/// `Data/Cache` honest without ever competing with a read that is still running.
pub fn clear_probe_cache() -> usize {
    let Some(dir) = data_dir().map(|root| root.join(CACHE_DIR)) else {
        return 0;
    };
    let Ok(entries) = fs::read_dir(&dir) else {
        return 0;
    };
    let mut removed = 0;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(PROBE_PREFIX) && fs::remove_file(entry.path()).is_ok() {
            removed += 1;
        }
    }
    removed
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

/// The GUI's config, when it has anything in it. `--ignore-config` on its own already leaves yt-dlp
/// with no preferences; pointing at a header-only file is the same thing with an extra read.
///
/// A config directory that cannot be resolved is not a reason to refuse the download — the user
/// loses their preferences for that run, not the download, and the panel has already said so.
pub fn config_location(app: &tauri::AppHandle) -> Option<PathBuf> {
    let current = layout(app).ok()?;
    let bytes = fs::read(&current.conf).ok()?;
    has_options(&bytes).then(|| current.conf.clone())
}

/// Comments and blank lines are not settings, so a file holding only the header reads as empty.
fn has_options(bytes: &[u8]) -> bool {
    bytes.split(|&byte| byte == b'\n').any(|line| {
        let line = String::from_utf8_lossy(line);
        let line = line.trim();
        !line.is_empty() && !line.starts_with('#')
    })
}

#[tauri::command]
pub fn config_paths(app: tauri::AppHandle) -> Result<LayoutView, String> {
    let current = layout(&app)?;
    Ok(LayoutView {
        conf_path: current.conf.display().to_string(),
        data_dir: current.data_dir.display().to_string(),
        fell_back: current.fell_back,
        fallback_reason: current.fallback_reason.as_ref().map(|failure| ProbeFailureView {
            path: failure.path.display().to_string(),
            stage: failure.stage.code(),
            os_error: failure.os_error,
        }),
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

/// The GUI's own config as an option map, for the one case where the panel has nothing stored: a
/// reinstall keeps the conf but the WebView profile holding the panel's copy may be gone.
/// An absent file is simply "no options", not an error worth showing.
#[tauri::command]
pub fn config_load(app: tauri::AppHandle) -> Result<serde_json::Value, String> {
    let current = layout(&app)?;
    if !current.conf.is_file() {
        return Ok(serde_json::Value::Object(serde_json::Map::new()));
    }
    Ok(serde_json::Value::Object(import::load(&current.conf)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_header_only_file_holds_no_options() {
        assert!(!has_options(b""));
        assert!(!has_options(b"\n\n   \n"));
        assert!(!has_options(b"# coding: utf-8\n# Generated by yt-dlp_GUI\n"));
        assert!(!has_options(b"  # indented comment\n"));
    }

    fn resolved_layout(root: &Path) -> paths::Layout {
        paths::Layout {
            data_dir: root.join("Data"),
            conf: paths::conf_path_under(root),
            logs_dir: None,
            fell_back: false,
            fallback_reason: None,
        }
    }

    #[test]
    fn a_flat_conf_is_moved_into_config() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("Data")).unwrap();
        let flat = paths::flat_conf_under(root.path());
        fs::write(&flat, b"-f bv*").unwrap();
        let resolved = resolved_layout(root.path());

        adopt_previous(&resolved, root.path(), None);

        assert_eq!(fs::read(&resolved.conf).unwrap(), b"-f bv*");
        assert!(!flat.exists(), "the old flat file must not linger next to Config/");
    }

    #[test]
    fn an_existing_conf_is_never_overwritten() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join("Data")).unwrap();
        fs::write(paths::flat_conf_under(root.path()), b"-f bv*").unwrap();
        let resolved = resolved_layout(root.path());
        fs::create_dir_all(resolved.conf.parent().unwrap()).unwrap();
        fs::write(&resolved.conf, b"-f ba").unwrap();

        adopt_previous(&resolved, root.path(), None);

        assert_eq!(fs::read(&resolved.conf).unwrap(), b"-f ba");
    }

    #[test]
    fn a_conf_from_the_per_user_root_is_adopted_when_the_install_one_is_empty() {
        let root = tempfile::tempdir().unwrap();
        let per_user = root.path().join("user");
        fs::create_dir_all(per_user.join("Data")).unwrap();
        // The shape an earlier release actually left behind there: flat, before `Config/` existed.
        fs::write(paths::flat_conf_under(&per_user), b"-x").unwrap();
        let resolved = resolved_layout(root.path());

        adopt_previous(&resolved, &per_user, None);

        assert_eq!(fs::read(&resolved.conf).unwrap(), b"-x");
    }

    #[test]
    fn any_option_line_counts() {
        assert!(has_options(b"# coding: utf-8\n-f ba\n"));
        assert!(has_options(b"-x"));
        assert!(has_options(b"# head\r\n--proxy 127.0.0.1:1080\r\n"));
    }
}
