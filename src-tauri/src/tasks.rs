//! One child process per download. The queue lives in the frontend; here we only own the handle
//! and translate yt-dlp's `PROGRESS {json}` lines into events.

use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};

use crate::cookies;
use crate::ytdlp;

const EV_PROGRESS: &str = "dl://progress";
const EV_LOG: &str = "dl://log";
const EV_DONE: &str = "dl://done";

/// `download:PROGRESS %(progress)j` — the only progress surface we parse; see DESIGN §4.4.
const PROGRESS_PREFIX: &str = "PROGRESS ";

#[derive(Default)]
pub struct Tasks(Arc<Mutex<HashMap<String, Child>>>);

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub percent: Option<f64>,
    pub speed_bps: Option<f64>,
    pub eta_sec: Option<f64>,
    pub downloaded_bytes: Option<u64>,
    pub total_bytes: Option<u64>,
    pub filename: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct ProgressEvent {
    task_id: String,
    #[serde(flatten)]
    progress: Progress,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct LogEvent {
    task_id: String,
    line: String,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct DoneEvent {
    task_id: String,
    code: i32,
    out_path: Option<String>,
}

/// Returns immediately; progress arrives through `dl://progress` / `dl://log` / `dl://done`.
#[tauri::command]
pub fn start_download(
    app: AppHandle,
    tasks: State<'_, Tasks>,
    task_id: String,
    url: String,
    format: String,
    out_dir: String,
    audio_only: bool,
    use_cookies: bool,
) -> Result<(), String> {
    let exe = ytdlp::find_tool("yt-dlp").ok_or_else(|| "E_NO_YTDLP".to_string())?;
    let mut cmd = Command::new(exe);
    cmd.args([
        "--newline",
        "--no-colors",
        "--progress-template",
        "download:PROGRESS %(progress)j",
        "-P",
        out_dir.as_str(),
        "-o",
        "%(title)s [%(id)s].%(ext)s",
        "-f",
        format.as_str(),
    ]);
    if audio_only {
        cmd.args(["-x", "--audio-format", "mp3"]);
    }
    if let Some(file) = cookies::cookie_file_for(&url, use_cookies) {
        cmd.arg("--cookies").arg(file);
    }
    cmd.arg(url.as_str());
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    ytdlp::hide_window(&mut cmd);

    let mut child = cmd.spawn().map_err(|e| format!("E_SPAWN_FAILED|{e}"))?;
    let stdout = child.stdout.take().ok_or_else(|| "E_SPAWN_FAILED|no stdout".to_string())?;
    let stderr = child.stderr.take().ok_or_else(|| "E_SPAWN_FAILED|no stderr".to_string())?;
    tasks.0.lock().map_err(|_| "E_SPAWN_FAILED|task table".to_string())?.insert(task_id.clone(), child);

    let out_path: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));

    // stderr is diagnostics only; yt-dlp writes its human-readable chatter there.
    {
        let app = app.clone();
        let task_id = task_id.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let _ = app.emit(EV_LOG, LogEvent { task_id: task_id.clone(), line });
            }
        });
    }

    // stdout owns the lifecycle: EOF means the process is gone, so the handle is reclaimed there.
    {
        let app = app.clone();
        let tasks = tasks.0.clone();
        let task_id = task_id.clone();
        let out_path = out_path.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if let Some(progress) = parse_progress_line(&line) {
                    let _ = app.emit(EV_PROGRESS, ProgressEvent { task_id: task_id.clone(), progress });
                } else {
                    if let Some(path) = parse_final_path(&line) {
                        if let Ok(mut slot) = out_path.lock() {
                            *slot = Some(path);
                        }
                    }
                    let _ = app.emit(EV_LOG, LogEvent { task_id: task_id.clone(), line });
                }
            }

            let child = tasks.lock().ok().and_then(|mut map| map.remove(&task_id));
            let code = child
                .map(|mut c| c.wait().ok().and_then(|s| s.code()).unwrap_or(-1))
                .unwrap_or(-1);
            let out = out_path.lock().ok().and_then(|slot| slot.clone());
            let _ = app.emit(EV_DONE, DoneEvent { task_id, code, out_path: out });
        });
    }

    Ok(())
}

#[tauri::command]
pub fn cancel(tasks: State<'_, Tasks>, task_id: String) -> Result<(), String> {
    let mut map = tasks.0.lock().map_err(|_| "E_CANCELLED|task table".to_string())?;
    match map.get_mut(&task_id) {
        // yt-dlp keeps the `.part` file, so a later run resumes instead of restarting.
        Some(child) => child.kill().map_err(|e| format!("E_CANCELLED|{e}")),
        None => Err("E_CANCELLED|no such task".to_string()),
    }
}

pub fn parse_progress_line(line: &str) -> Option<Progress> {
    let json = line.strip_prefix(PROGRESS_PREFIX)?;
    let v: Value = serde_json::from_str(json).ok()?;

    Some(Progress {
        percent: v.get("percent").and_then(Value::as_f64).or_else(|| {
            // Older builds only emit the formatted string.
            v.get("_percent_str")
                .and_then(Value::as_str)
                .and_then(|s| s.trim().trim_end_matches('%').parse().ok())
        }),
        speed_bps: v.get("speed").and_then(Value::as_f64),
        eta_sec: v.get("eta").and_then(Value::as_f64),
        downloaded_bytes: v.get("downloaded_bytes").and_then(Value::as_u64),
        total_bytes: v
            .get("total_bytes")
            .and_then(Value::as_u64)
            .or_else(|| v.get("total_bytes_estimate").and_then(Value::as_u64)),
        filename: v.get("filename").and_then(Value::as_str).map(str::to_string),
    })
}

/// The final file name, taken from the lines yt-dlp prints after the download completes.
pub fn parse_final_path(line: &str) -> Option<String> {
    if let Some((_, rest)) = line.split_once("Merging formats into \"") {
        return rest.rsplit_once('"').map(|(path, _)| path.to_string());
    }
    for marker in ["[ExtractAudio] Destination: ", "[download] Destination: "] {
        if let Some((_, rest)) = line.split_once(marker) {
            return Some(rest.trim().to_string());
        }
    }
    None
}
