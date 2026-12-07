//! Where the GUI keeps its own files.
//!
//! First choice is a folder next to the executable, which keeps a portable install self-contained
//! and carries it along when the folder is moved. That directory is only usable when it is
//! writable — an install under `C:\Program Files` is not, without elevation — so the fallback is
//! the per-user directory, and the UI says which one won.
//!
//! `Logs` follows the same rule, and the same fallback root: `Data/` and `Logs/` always sit under one
//! directory, because a user looking for their logs has no reason to learn that Windows keeps two
//! kinds of per-user folders. The fallback is the local app data directory — a log never needs to
//! travel with a roaming profile. A missing log folder is not a reason to refuse to start, so
//! `logs_dir` is `Option` where `data_dir` is not.

use std::fs;
use std::path::{Path, PathBuf};

const DATA_DIR: &str = "Data";
/// The conf gets a folder of its own: `Data/` also holds `Cookies/`, and a bare `yt-dlp.conf`
/// sitting next to a directory reads like a misfiled file rather than the app's settings.
const CONFIG_DIR: &str = "Config";
const CONF_FILE: &str = "yt-dlp.conf";
const LOGS_DIR: &str = "Logs";
const PROBE_FILE: &str = ".write-probe";

/// Where the conf sits under a given root. The per-user root is probed through this when deciding
/// whether an earlier release left the user's settings somewhere else.
pub fn conf_path_under(root: &Path) -> PathBuf {
    root.join(DATA_DIR).join(CONFIG_DIR).join(CONF_FILE)
}

/// The flat `Data/yt-dlp.conf` that releases up to alpha.16 wrote. Only a migration source now — the
/// lookup keeps it so an upgraded portable install does not look like a settings reset.
pub fn flat_conf_under(root: &Path) -> PathBuf {
    root.join(DATA_DIR).join(CONF_FILE)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub data_dir: PathBuf,
    pub conf: PathBuf,
    /// The root holding `gui/` and `yt-dlp/`. `None` when neither location accepted a probe file;
    /// the app then runs without file logging instead of failing to start over it.
    pub logs_dir: Option<PathBuf>,
    /// The executable's own folder was unusable for `Data/`, so the conf lives in the per-user
    /// directory. The UI has to name the real location, or `Data/` next to the exe looks like it
    /// should exist and never does.
    pub fell_back: bool,
    /// Why the install folder lost. "Not writable" alone is unactionable — a user looking at a
    /// folder they can write to has no way to argue with it unless the message names the path that
    /// was probed and the step that failed.
    pub fallback_reason: Option<ProbeFailure>,
}

/// The step that rejected the probe. Enum rather than a sentence: the backend carries no words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// `executable_dir()` itself came back `None` — nothing was ever probed.
    UnknownExeDir,
    CreateDir,
    WriteProbe,
}

impl Stage {
    /// Stable identifier the frontend maps to a translated sentence.
    pub fn code(self) -> &'static str {
        match self {
            Stage::UnknownExeDir => "unknown-exe-dir",
            Stage::CreateDir => "create-dir",
            Stage::WriteProbe => "write-probe",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeFailure {
    pub path: PathBuf,
    pub stage: Stage,
    /// `raw_os_error()`; `None` when the failure did not come from the OS.
    pub os_error: Option<i32>,
}

pub fn resolve(exe_dir: Option<&Path>, fallback_root: &Path) -> Result<Layout, String> {
    let logs_dir = usable_logs_dir(exe_dir, fallback_root);
    let mut failure = None;
    if let Some(dir) = exe_dir {
        let data = dir.join(DATA_DIR);
        match writable(&data) {
            Ok(()) => return Ok(Layout::new(data, logs_dir, false, None)),
            Err((stage, os_error)) => {
                failure = Some(ProbeFailure {
                    path: data,
                    stage,
                    os_error,
                })
            }
        }
    } else {
        failure = Some(ProbeFailure {
            path: PathBuf::new(),
            stage: Stage::UnknownExeDir,
            os_error: None,
        });
    }
    let data = fallback_root.join(DATA_DIR);
    match writable(&data) {
        Ok(()) => Ok(Layout::new(data, logs_dir, true, failure)),
        Err(_) => Err(format!("E_CONFIG_UNWRITABLE|{}", data.display())),
    }
}

/// Install folder first, then the local app data directory. Both are probed with a real write: a
/// `create_dir_all` that succeeds says nothing about the write that follows.
fn usable_logs_dir(exe_dir: Option<&Path>, fallback_root: &Path) -> Option<PathBuf> {
    if let Some(dir) = exe_dir {
        let logs = dir.join(LOGS_DIR);
        if writable(&logs).is_ok() {
            return Some(logs);
        }
    }
    let logs = fallback_root.join(LOGS_DIR);
    writable(&logs).is_ok().then_some(logs)
}

/// Carries which step failed and the OS error with it: `false` alone cannot tell "the folder does
/// not exist and cannot be created" apart from "it exists but this account may not write there".
fn writable(dir: &Path) -> Result<(), (Stage, Option<i32>)> {
    if let Err(err) = fs::create_dir_all(dir) {
        return Err((Stage::CreateDir, err.raw_os_error()));
    }
    let probe = dir.join(PROBE_FILE);
    if let Err(err) = fs::write(&probe, b"") {
        return Err((Stage::WriteProbe, err.raw_os_error()));
    }
    let _ = fs::remove_file(&probe);
    Ok(())
}

impl Layout {
    fn new(
        data_dir: PathBuf,
        logs_dir: Option<PathBuf>,
        fell_back: bool,
        fallback_reason: Option<ProbeFailure>,
    ) -> Self {
        let conf = data_dir.join(CONFIG_DIR).join(CONF_FILE);
        Self {
            data_dir,
            conf,
            logs_dir,
            fell_back,
            fallback_reason,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `tempfile` is already a dependency for the atomic write, so the tests borrow it rather than
    /// inventing unique temp names.
    fn tmp() -> tempfile::TempDir {
        tempfile::tempdir().expect("tempdir")
    }

    /// Fails `create_dir_all` on every platform: a path component is a regular file.
    fn blocked(parent: &Path) -> PathBuf {
        fs::create_dir_all(parent).expect("parent");
        let blocker = parent.join("not-a-directory");
        fs::write(&blocker, b"").expect("write blocker");
        blocker
    }

    #[test]
    fn a_writable_install_folder_wins() {
        let root = tmp();
        let exe = root.path().join("app");
        fs::create_dir_all(&exe).unwrap();

        let layout = resolve(Some(&exe), &root.path().join("user"))
        .unwrap();

        assert!(!layout.fell_back);
        assert_eq!(layout.data_dir, exe.join("Data"));
        assert_eq!(layout.conf, conf_path_under(&exe));
        assert_eq!(layout.conf, exe.join("Data").join("Config").join("yt-dlp.conf"));
        assert_eq!(layout.logs_dir, Some(exe.join("Logs")));
        assert!(layout.data_dir.is_dir());
    }

    #[test]
    fn a_blocked_probe_reports_the_step_and_the_path() {
        let root = tmp();
        let exe = blocked(root.path());
        let fallback = root.path().join("user");

        let layout = resolve(Some(&exe), &fallback).unwrap();

        let reason = layout.fallback_reason.expect("reason");
        assert_eq!(reason.stage, Stage::CreateDir);
        assert_eq!(reason.path, exe.join(DATA_DIR));
        assert_eq!(reason.stage.code(), "create-dir");
    }

    #[test]
    fn an_unknown_exe_dir_blames_the_lookup_not_a_folder() {
        let root = tmp();
        let layout = resolve(None, &root.path().join("user")).unwrap();

        assert!(layout.fell_back);
        let reason = layout.fallback_reason.expect("reason");
        assert_eq!(reason.stage, Stage::UnknownExeDir);
        assert!(reason.path.as_os_str().is_empty());
    }

    #[test]
    fn a_writable_install_folder_reports_no_reason() {
        let root = tmp();
        let exe = root.path().join("app");
        fs::create_dir_all(&exe).unwrap();

        let layout = resolve(Some(&exe), &root.path().join("user"))
        .unwrap();

        assert!(!layout.fell_back);
        assert!(layout.fallback_reason.is_none());
    }

    #[test]
    fn an_unwritable_install_folder_falls_back() {
        let root = tmp();
        let exe = blocked(root.path());
        let fallback = root.path().join("user");

        let layout = resolve(Some(&exe), &fallback).unwrap();

        assert!(layout.fell_back);
        assert_eq!(layout.data_dir, fallback.join("Data"));
        assert_eq!(layout.conf, conf_path_under(&fallback));
        assert_eq!(layout.logs_dir, Some(fallback.join("Logs")));
    }

    #[test]
    fn an_unknown_install_folder_falls_back() {
        let root = tmp();
        let fallback = root.path().join("user");

        let layout = resolve(None, &fallback).unwrap();

        assert!(layout.fell_back);
        assert_eq!(layout.data_dir, fallback.join("Data"));
        assert_eq!(layout.logs_dir, Some(fallback.join("Logs")));
    }

    #[test]
    fn two_unwritable_locations_are_an_error() {
        let root = tmp();
        let exe = blocked(&root.path().join("app"));
        let fallback = blocked(&root.path().join("user"));

        let err = resolve(Some(&exe), &fallback).unwrap_err();

        assert!(err.starts_with("E_CONFIG_UNWRITABLE|"), "{err}");
    }

    #[test]
    fn the_probe_file_does_not_survive() {
        let root = tmp();
        let exe = root.path().join("app");
        fs::create_dir_all(&exe).unwrap();

        resolve(Some(&exe), &root.path().join("user"))
        .unwrap();

        assert!(!exe.join("Data").join(PROBE_FILE).exists());
        assert!(!exe.join("Logs").join(PROBE_FILE).exists());
    }

    /// A dead log location must not take the config down with it: the app can still run, it just
    /// has nowhere to write logs.
    #[test]
    fn a_dead_log_location_leaves_the_conf_alone() {
        let root = tmp();
        let fallback = root.path().join("user");
        fs::create_dir_all(&fallback).unwrap();
        // A file sitting where `Logs/` should go: the folder cannot be created, the conf still can.
        fs::write(fallback.join(LOGS_DIR), b"").unwrap();

        let layout = resolve(None, &fallback).unwrap();

        assert_eq!(layout.logs_dir, None);
        assert_eq!(layout.data_dir, fallback.join("Data"));
    }
}
