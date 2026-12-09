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

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

use crate::config;
use crate::ytdlp;

const SAMPLE: &str = include_str!("../resources/sample-info.json");
const SAMPLE_FILE: &str = "sample-info.json";

/// What yt-dlp uses when the box is empty, so an unset row still shows a result.
const DEFAULT_TEMPLATE: &str = "%(title)s [%(id)s].%(ext)s";

/// The one line the format rows read back: which format won, at what size, in what codecs.
const STREAM_PRINT: &str = "%(format_id)s|%(resolution)s|%(vcodec)s|%(acodec)s";

/// Answers are memoised on disk. A template that has not changed cannot produce a different name,
/// and the run costs a process — doing that again on every visit to the settings page, or after a
/// restart, is waste the user can feel.
const CACHE_FILE: &str = "preview-cache.json";

/// Guards the read-modify-write of the cache: several rows can finish at the same moment.
static CACHE_LOCK: Mutex<()> = Mutex::new(());

/// `--version` is itself a process, so ask once per run of the app.
static YTDLP_VERSION: OnceLock<String> = OnceLock::new();

/// Far more than a panel can hold; the cap keeps a junk file from growing without a bound.
const MAX_ENTRIES: usize = 200;

type Cache = HashMap<String, Preview>;

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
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
    let dir = config::cache_dir().ok_or_else(|| "E_NO_CACHE_DIR".to_string())?;

    let version = YTDLP_VERSION
        .get_or_init(|| ytdlp::version_of(&exe, &["--version"]).unwrap_or_default())
        .clone();
    let key = cache_key(&version, option, value);
    if let Some(hit) = recall(&dir, &key) {
        return Ok(hit);
    }

    let mut cmd = Command::new(exe);
    // `--simulate` is what keeps this from becoming a download; `--ignore-config` keeps the user's
    // own yt-dlp config out of a preview that is about the GUI's settings.
    cmd.args(["--ignore-config", "--encoding", "utf-8", "--simulate"]);
    cmd.arg("--load-info-json").arg(sample_path(&dir)?);
    cmd.arg("--print").arg(job.print);
    cmd.args(&job.args);
    ytdlp::hide_window(&mut cmd);

    let out = cmd.output().map_err(|e| format!("E_SPAWN_FAILED|{e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let answer = Preview {
        line: read_answer(option, &stdout),
        error: stderr
            .lines()
            .map(str::trim)
            .find(|line| line.starts_with("ERROR"))
            .map(str::to_string),
    };
    remember(&dir, key, &answer);
    Ok(answer)
}

/// The version leads: an upgraded yt-dlp can answer differently — a new field, a changed default —
/// and a name computed by the old one must not outlive it. Releasing an update therefore invalidates
/// nothing explicitly; the old keys simply stop being asked for.
fn cache_key(version: &str, option: &str, value: &str) -> String {
    format!("{version}\u{0}{option}\u{0}{value}")
}

fn read_cache(dir: &Path) -> Cache {
    std::fs::read_to_string(dir.join(CACHE_FILE))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn recall(dir: &Path, key: &str) -> Option<Preview> {
    let _guard = CACHE_LOCK.lock().ok()?;
    read_cache(dir).remove(key)
}

/// Read-modify-write under one lock: rows that finish together would otherwise clobber each other's
/// entries. A failure to write is not worth failing the preview over — the answer is already right.
fn remember(dir: &Path, key: String, answer: &Preview) {
    let Ok(_guard) = CACHE_LOCK.lock() else {
        return;
    };
    let mut cache = read_cache(dir);
    if cache.len() >= MAX_ENTRIES {
        cache.clear();
    }
    cache.insert(key, answer.clone());
    if let Ok(text) = serde_json::to_string(&cache) {
        let _ = std::fs::write(dir.join(CACHE_FILE), text);
    }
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
fn sample_path(dir: &Path) -> Result<PathBuf, String> {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ytdlp-gui-preview-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn a_key_carries_the_version_so_an_upgrade_invalidates_it() {
        assert_ne!(
            cache_key("2026.12.06", "-o", "%(title)s"),
            cache_key("2026.12.07", "-o", "%(title)s")
        );
        assert_ne!(
            cache_key("v", "-o", "a"),
            cache_key("v", "-o", "b"),
            "the value is part of the key"
        );
    }

    #[test]
    fn what_was_remembered_is_recalled() {
        let dir = temp_dir("roundtrip");
        let answer = Preview {
            line: Some("示例视频标题.webm".to_string()),
            error: None,
        };
        remember(&dir, cache_key("v", "-o", "%(title)s"), &answer);
        assert_eq!(recall(&dir, &cache_key("v", "-o", "%(title)s")), Some(answer));
    }

    #[test]
    fn an_unknown_value_is_not_invented() {
        let dir = temp_dir("miss");
        assert_eq!(recall(&dir, &cache_key("v", "-o", "%(title)s")), None);
    }

    #[test]
    fn the_cache_survives_a_reload_because_it_is_on_disk() {
        let dir = temp_dir("reload");
        let answer = Preview {
            line: Some("x.mp4".to_string()),
            error: Some("ERROR: nope".to_string()),
        };
        remember(&dir, cache_key("v", "-f", "bv"), &answer);
        assert_eq!(read_cache(&dir).len(), 1, "written to {CACHE_FILE}");
        assert_eq!(recall(&dir, &cache_key("v", "-f", "bv")), Some(answer));
    }

    #[test]
    fn a_full_cache_starts_over_instead_of_growing() {
        let dir = temp_dir("cap");
        for i in 0..MAX_ENTRIES {
            remember(&dir, cache_key("v", "-o", &format!("{i}")), &Preview::default());
        }
        remember(&dir, cache_key("v", "-o", "last"), &Preview::default());
        let cache = read_cache(&dir);
        assert!(cache.len() <= MAX_ENTRIES, "cache stayed bounded: {}", cache.len());
        assert!(cache.contains_key(&cache_key("v", "-o", "last")));
    }
}
