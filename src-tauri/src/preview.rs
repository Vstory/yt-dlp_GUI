//! What a setting turns into, answered by yt-dlp itself on a fixed sample.
//!
//! The settings page cannot compute these results on its own. Truncation, strftime formatting, the
//! extension after a merge, and the characters Windows refuses in a filename are all yt-dlp's rules;
//! a second implementation would drift, and the drift would be invisible until a user's files were
//! named something else. `--load-info-json` with `--print filename` runs that same code on a sample
//! that ships with the app, so there is no network and no download.
//!
//! Same route the README takes to explain a template: one made-up video, its real output shown.
//!
//! What this module deliberately does *not* do is complain about a misspelt field. yt-dlp will not:
//! `%(titel)s` quietly becomes `NA`, so the panel checks the template against its own field list
//! before asking here.

use serde::Serialize;
use std::path::PathBuf;
use std::process::Command;

use crate::config;
use crate::ytdlp;

const SAMPLE: &str = include_str!("../resources/sample-info.json");
const SAMPLE_FILE: &str = "sample-info.json";

/// What yt-dlp uses when the box is empty, so an unset row still shows a result.
const DEFAULT_TEMPLATE: &str = "%(title)s [%(id)s].%(ext)s";

#[derive(Debug, Default, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    /// The filename the template produces. `None` means yt-dlp printed nothing at all.
    pub line: Option<String>,
    /// yt-dlp's own complaint, kept so the row can say why instead of going blank.
    pub error: Option<String>,
}

/// The argv a row adds to the preview run, or `None` when that row has nothing to preview.
///
/// `-P` alone decides nothing about a filename: it is paired with a minimal `-o` so the answer is a
/// path rather than a default template's name, and the two rows stay independent of each other.
pub fn args_for(option: &str, value: &str) -> Option<Vec<String>> {
    let template = value.trim();
    match option {
        "-o" => {
            let chosen = if template.is_empty() { DEFAULT_TEMPLATE } else { template };
            Some(vec!["-o".to_string(), chosen.to_string()])
        }
        "-P" if !template.is_empty() => Some(vec![
            "-P".to_string(),
            template.to_string(),
            "-o".to_string(),
            "%(id)s.%(ext)s".to_string(),
        ]),
        _ => None,
    }
}

pub fn run(option: &str, value: &str) -> Result<Preview, String> {
    let Some(extra) = args_for(option, value) else {
        return Ok(Preview::default());
    };
    let exe = ytdlp::find_tool("yt-dlp").ok_or_else(|| "E_NO_YTDLP".to_string())?;
    let mut cmd = Command::new(exe);
    // `--simulate` is what keeps this from becoming a download; `--ignore-config` keeps the user's
    // own yt-dlp config out of a preview that is about the GUI's settings.
    cmd.args(["--ignore-config", "--encoding", "utf-8", "--simulate"]);
    cmd.arg("--load-info-json").arg(sample_path()?);
    cmd.arg("--print").arg("filename");
    cmd.args(extra);
    ytdlp::hide_window(&mut cmd);

    let out = cmd.output().map_err(|e| format!("E_SPAWN_FAILED|{e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    Ok(Preview {
        line: stdout
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(str::to_string),
        error: stderr
            .lines()
            .map(str::trim)
            .find(|line| line.starts_with("ERROR"))
            .map(str::to_string),
    })
}

/// The sample lands in `Data/Cache` because `--load-info-json` wants a path, not a pipe. It carries
/// no `probe-` prefix, so the startup sweep leaves it alone.
fn sample_path() -> Result<PathBuf, String> {
    let dir = config::cache_dir().ok_or_else(|| "E_NO_CACHE_DIR".to_string())?;
    let path = dir.join(SAMPLE_FILE);
    if !path.exists() {
        std::fs::write(&path, SAMPLE).map_err(|e| format!("E_SAMPLE_WRITE|{e}"))?;
    }
    Ok(path)
}

#[tauri::command]
pub async fn preview_option(option: String, value: String) -> Result<Preview, String> {
    tauri::async_runtime::spawn_blocking(move || run(&option, &value))
        .await
        .map_err(|e| format!("E_SPAWN_FAILED|{e}"))?
}
