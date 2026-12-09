//! What a setting turns into, answered by yt-dlp itself on a fixed sample.
//!
//! The settings page cannot compute these results on its own. Truncation, strftime formatting, the
//! extension after a merge, format selection and the characters Windows refuses in a filename are all
//! yt-dlp's rules; a second implementation would drift, and the drift would stay invisible until a
//! user's files were named something else. `--load-info-json` runs that same code on a sample that
//! ships with the app, so there is no network and no download.
//!
//! Same route the README takes to explain a template: one made-up video, its real output shown.
//!
//! What this module deliberately does *not* do is complain about a misspelt field. yt-dlp will not:
//! `%(titel)s` quietly becomes `NA`, so the panel checks the template against its own field list
//! before asking here.

use serde::Serialize;
use serde_json::{Map, Value};
use std::path::PathBuf;
use std::process::Command;

use crate::config;
use crate::ytdlp;

const SAMPLE: &str = include_str!("../resources/sample-info.json");
const SAMPLE_FILE: &str = "sample-info.json";

/// What yt-dlp uses when the box is empty, so an unset row still shows a result.
const DEFAULT_TEMPLATE: &str = "%(title)s [%(id)s].%(ext)s";

/// The one line the format rows read back: which format won, at what size, in what codecs.
const STREAM_PRINT: &str = "%(format_id)s|%(resolution)s|%(vcodec)s|%(acodec)s";

#[derive(Debug, Default, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    /// One readable line: a filename, a chosen format, or the languages that survive the filter.
    pub line: Option<String>,
    /// yt-dlp's own complaint, kept so the row can say why instead of going blank.
    pub error: Option<String>,
}

/// One preview run: the arguments a row adds, and the `--print` that reads the answer back.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub args: Vec<String>,
    pub print: &'static str,
}

/// The run a row asks for, or `None` when that row has nothing to show.
///
/// `-P` alone decides nothing about a filename: it is paired with a minimal `-o` so the answer is a
/// path rather than a default template's name. `-S` only sorts, so it needs a `-f` to sort — the
/// same `bv*+ba/b` yt-dlp itself defaults to. Neither row reaches into another row's setting.
pub fn job_for(option: &str, value: &str) -> Option<Job> {
    let text = value.trim();
    let pair = |flag: &str, extra: Vec<&str>| {
        let mut args = vec![flag.to_string(), text.to_string()];
        args.extend(extra.into_iter().map(str::to_string));
        args
    };
    match option {
        "-o" => Some(Job {
            args: vec![
                "-o".to_string(),
                if text.is_empty() { DEFAULT_TEMPLATE } else { text }.to_string(),
            ],
            print: "filename",
        }),
        "-P" if !text.is_empty() => Some(Job {
            args: pair("-P", vec!["-o", "%(id)s.%(ext)s"]),
            print: "filename",
        }),
        "-f" | "formatExpr" if !text.is_empty() => Some(Job {
            args: pair("-f", vec![]),
            print: STREAM_PRINT,
        }),
        "-S" if !text.is_empty() => Some(Job {
            args: pair("-S", vec!["-f", "bv*+ba/b"]),
            print: STREAM_PRINT,
        }),
        // Both kinds of captions are asked for, because "which languages will I get" is not a
        // question about manual subtitles alone; the filter is what the row is about.
        "--sub-langs" if !text.is_empty() => Some(Job {
            args: vec![
                "--write-subs".to_string(),
                "--write-auto-subs".to_string(),
                "--sub-langs".to_string(),
                text.to_string(),
            ],
            print: "%(requested_subtitles)j",
        }),
        _ => None,
    }
}

pub fn run(option: &str, value: &str) -> Result<Preview, String> {
    let Some(job) = job_for(option, value) else {
        return Ok(Preview::default());
    };
    let exe = ytdlp::find_tool("yt-dlp").ok_or_else(|| "E_NO_YTDLP".to_string())?;
    let mut cmd = Command::new(exe);
    // `--simulate` is what keeps this from becoming a download; `--ignore-config` keeps the user's
    // own yt-dlp config out of a preview that is about the GUI's settings.
    cmd.args(["--ignore-config", "--encoding", "utf-8", "--simulate"]);
    cmd.arg("--load-info-json").arg(sample_path()?);
    cmd.arg("--print").arg(job.print);
    cmd.args(&job.args);
    ytdlp::hide_window(&mut cmd);

    let out = cmd.output().map_err(|e| format!("E_SPAWN_FAILED|{e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    Ok(Preview {
        line: read_answer(option, &stdout),
        error: stderr
            .lines()
            .map(str::trim)
            .find(|line| line.starts_with("ERROR"))
            .map(str::to_string),
    })
}

/// Turns one printed line into something worth reading.
///
/// `NA` and `none` are yt-dlp's words for "that stream has no such field", not values: an audio-only
/// format has no resolution, and printing the word would look like an answer.
fn read_answer(option: &str, raw: &str) -> Option<String> {
    let line = raw.lines().map(str::trim).find(|line| !line.is_empty())?;
    match option {
        "--sub-langs" => {
            let map: Map<String, Value> = serde_json::from_str(line).ok()?;
            let mut languages: Vec<&String> = map.keys().collect();
            languages.sort();
            if languages.is_empty() {
                None
            } else {
                Some(languages.iter().map(|key| key.as_str()).collect::<Vec<_>>().join(", "))
            }
        }
        "-f" | "formatExpr" | "-S" => {
            let parts: Vec<&str> = line
                .split('|')
                .map(str::trim)
                .filter(|part| !part.is_empty() && *part != "NA" && *part != "none")
                .collect();
            if parts.is_empty() {
                None
            } else {
                Some(parts.join(" · "))
            }
        }
        _ => Some(line.to_string()),
    }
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
