//! Where the GUI keeps its own yt-dlp config.
//!
//! First choice is a `Data` folder next to the executable, which keeps a portable install
//! self-contained and travels with it when the folder is moved. That directory is only usable when
//! it is writable — an install under `C:\Program Files` is not, without elevation — so the fallback
//! is the per-user config directory, and the UI says which one won.

use std::fs;
use std::path::{Path, PathBuf};

const DATA_DIR: &str = "Data";
const CONF_FILE: &str = "yt-dlp.conf";
const PROBE_FILE: &str = ".write-probe";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub data_dir: PathBuf,
    pub conf: PathBuf,
    /// The executable's own folder was used only when it is writable; otherwise this is true and the
    /// UI has to name the real location.
    pub fell_back: bool,
}

pub fn resolve(exe_dir: Option<&Path>, fallback_root: &Path) -> Result<Layout, String> {
    if let Some(dir) = exe_dir {
        let data = dir.join(DATA_DIR);
        if writable(&data) {
            return Ok(Layout::new(data, false));
        }
    }
    let data = fallback_root.join(DATA_DIR);
    if writable(&data) {
        return Ok(Layout::new(data, true));
    }
    Err(format!("E_CONFIG_UNWRITABLE|{}", data.display()))
}

/// A directory is usable only if a file can actually land in it: `create_dir_all` succeeding says
/// nothing about the write that follows, and a read-only Program Files folder fails exactly there.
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
    fn new(data_dir: PathBuf, fell_back: bool) -> Self {
        let conf = data_dir.join(CONF_FILE);
        Self { data_dir, conf, fell_back }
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

        let layout = resolve(Some(&exe), &root.path().join("user")).unwrap();

        assert!(!layout.fell_back);
        assert_eq!(layout.data_dir, exe.join("Data"));
        assert_eq!(layout.conf, exe.join("Data").join("yt-dlp.conf"));
        assert!(layout.data_dir.is_dir());
    }

    #[test]
    fn an_unwritable_install_folder_falls_back() {
        let root = tmp();
        let exe = blocked(root.path());
        let fallback = root.path().join("user");

        let layout = resolve(Some(&exe), &fallback).unwrap();

        assert!(layout.fell_back);
        assert_eq!(layout.data_dir, fallback.join("Data"));
        assert_eq!(layout.conf, fallback.join("Data").join("yt-dlp.conf"));
    }

    #[test]
    fn an_unknown_install_folder_falls_back() {
        let root = tmp();
        let fallback = root.path().join("user");

        let layout = resolve(None, &fallback).unwrap();

        assert!(layout.fell_back);
        assert_eq!(layout.conf, fallback.join("Data").join("yt-dlp.conf"));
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

        resolve(Some(&exe), &root.path().join("user")).unwrap();

        assert!(!exe.join("Data").join(PROBE_FILE).exists());
    }
}
