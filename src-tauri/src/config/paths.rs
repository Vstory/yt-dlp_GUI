//! Where the GUI keeps its own files.
//!
//! First choice is a folder next to the executable, which keeps a portable install self-contained
//! and carries it along when the folder is moved. That directory is only usable when it is
//! writable — an install under `C:\Program Files` is not, without elevation — so the fallback is
//! the per-user directory, and the UI says which one won.
//!
//! `Logs` follows the same rule but falls back to the *local* app data directory rather than
//! roaming: logs never need to travel with a roaming profile, and a missing log folder is not a
//! reason to refuse to start, so `logs_dir` is `Option` where `data_dir` is not.

use std::fs;
use std::path::{Path, PathBuf};

const DATA_DIR: &str = "Data";
const CONF_FILE: &str = "yt-dlp.conf";
const LOGS_DIR: &str = "Logs";
const PROBE_FILE: &str = ".write-probe";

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
}

pub fn resolve(
    exe_dir: Option<&Path>,
    fallback_root: &Path,
    logs_fallback_root: &Path,
) -> Result<Layout, String> {
    let logs_dir = usable_logs_dir(exe_dir, logs_fallback_root);
    if let Some(dir) = exe_dir {
        let data = dir.join(DATA_DIR);
        if writable(&data) {
            return Ok(Layout::new(data, logs_dir, false));
        }
    }
    let data = fallback_root.join(DATA_DIR);
    if writable(&data) {
        return Ok(Layout::new(data, logs_dir, true));
    }
    Err(format!("E_CONFIG_UNWRITABLE|{}", data.display()))
}

/// Install folder first, then the local app data directory. Both are probed with a real write: a
/// `create_dir_all` that succeeds says nothing about the write that follows.
fn usable_logs_dir(exe_dir: Option<&Path>, fallback_root: &Path) -> Option<PathBuf> {
    if let Some(dir) = exe_dir {
        let logs = dir.join(LOGS_DIR);
        if writable(&logs) {
            return Some(logs);
        }
    }
    let logs = fallback_root.join(LOGS_DIR);
    writable(&logs).then_some(logs)
}

fn writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(PROBE_FILE);
    if fs::write(&probe, b"").is_err() {
        return false;
    }
    let _ = fs::remove_file(&probe);
    true
}

impl Layout {
    fn new(data_dir: PathBuf, logs_dir: Option<PathBuf>, fell_back: bool) -> Self {
        let conf = data_dir.join(CONF_FILE);
        Self {
            data_dir,
            conf,
            logs_dir,
            fell_back,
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

        let layout = resolve(
            Some(&exe),
            &root.path().join("user"),
            &root.path().join("local"),
        )
        .unwrap();

        assert!(!layout.fell_back);
        assert_eq!(layout.data_dir, exe.join("Data"));
        assert_eq!(layout.conf, exe.join("Data").join("yt-dlp.conf"));
        assert_eq!(layout.logs_dir, Some(exe.join("Logs")));
        assert!(layout.data_dir.is_dir());
    }

    #[test]
    fn an_unwritable_install_folder_falls_back() {
        let root = tmp();
        let exe = blocked(root.path());
        let fallback = root.path().join("user");
        let local = root.path().join("local");

        let layout = resolve(Some(&exe), &fallback, &local).unwrap();

        assert!(layout.fell_back);
        assert_eq!(layout.data_dir, fallback.join("Data"));
        assert_eq!(layout.conf, fallback.join("Data").join("yt-dlp.conf"));
        assert_eq!(layout.logs_dir, Some(local.join("Logs")));
    }

    #[test]
    fn an_unknown_install_folder_falls_back() {
        let root = tmp();
        let fallback = root.path().join("user");
        let local = root.path().join("local");

        let layout = resolve(None, &fallback, &local).unwrap();

        assert!(layout.fell_back);
        assert_eq!(layout.data_dir, fallback.join("Data"));
        assert_eq!(layout.logs_dir, Some(local.join("Logs")));
    }

    #[test]
    fn two_unwritable_locations_are_an_error() {
        let root = tmp();
        let exe = blocked(&root.path().join("app"));
        let fallback = blocked(&root.path().join("user"));

        let err = resolve(Some(&exe), &fallback, &root.path().join("local")).unwrap_err();

        assert!(err.starts_with("E_CONFIG_UNWRITABLE|"), "{err}");
    }

    #[test]
    fn the_probe_file_does_not_survive() {
        let root = tmp();
        let exe = root.path().join("app");
        fs::create_dir_all(&exe).unwrap();

        resolve(
            Some(&exe),
            &root.path().join("user"),
            &root.path().join("local"),
        )
        .unwrap();

        assert!(!exe.join("Data").join(PROBE_FILE).exists());
        assert!(!exe.join("Logs").join(PROBE_FILE).exists());
    }

    /// A dead log location must not take the config down with it: the app can still run, it just
    /// has nowhere to write logs.
    #[test]
    fn a_dead_log_location_leaves_the_conf_alone() {
        let root = tmp();
        let local = blocked(&root.path().join("local"));

        let layout = resolve(None, &root.path().join("user"), &local).unwrap();

        assert_eq!(layout.logs_dir, None);
        assert_eq!(layout.data_dir, root.path().join("user").join("Data"));
    }
}
