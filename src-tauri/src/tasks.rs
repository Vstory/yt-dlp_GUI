//! One child process per download. The queue lives in the frontend; here we only own the handle
//! and translate yt-dlp's `PROGRESS {json}` lines into events.

use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};

use crate::config;
use crate::cookies;
use crate::ytdlp;

const EV_PROGRESS: &str = "dl://progress";
const EV_LOG: &str = "dl://log";
const EV_DONE: &str = "dl://done";

/// `download:PROGRESS %(progress)j` — the only progress surface we parse; see DESIGN §4.4.
const PROGRESS_PREFIX: &str = "PROGRESS ";

/// Reads a child stream line by line without ever giving up on it.
///
/// `BufRead::lines()` yields `Err` on the first non-UTF-8 byte, and any loop that stops there drops
/// the reader — closing the pipe. yt-dlp's next write to stdout then fails, and Windows reports a
/// broken pipe as `EINVAL`, so the user sees `ERROR: [Errno 22] Invalid argument` mid-download. A
/// mis-decoded line must cost that one line, never the rest of the stream.
fn read_lines<R: BufRead>(mut reader: R, mut emit: impl FnMut(String)) {
    let mut buf = Vec::new();
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) | Err(_) => return,
            Ok(_) => {
                let line = String::from_utf8_lossy(&buf);
                emit(line.trim_end_matches(['\n', '\r']).to_string());
            }
        }
    }
}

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

/// The command line one download runs with.
///
/// Kept out of `start_download` so a test can assert on it without an `AppHandle`. `-P`, `-f` and
/// `-x` are deliberately absent: they belong to the option panel, reach yt-dlp through the config
/// file, and repeating them here is exactly what used to make the panel's format choice ineffective.
pub fn download_args(config: Option<&Path>, url: &str, cookie: Option<&Path>) -> Vec<String> {
    // Always ignored: a config the user maintains for their own `yt-dlp` runs must not leak into a
    // download the GUI configured. What the GUI writes is then the only source of preferences, and
    // the option panel is a complete picture of them.
    let mut args: Vec<String> = vec!["--ignore-config".into()];
    // Pointing at an empty file would be the same as not pointing at one, with an extra read.
    if let Some(path) = config {
        args.push("--config-locations".into());
        args.push(path.display().to_string());
    }
    args.extend([
        "--newline".to_string(),
        "--no-colors".to_string(),
        // Pins the child's output encoding: without it a zh-CN Windows writes cp936, and the
        // progress JSON carries the (possibly non-ASCII) filename.
        "--encoding".to_string(),
        "utf-8".to_string(),
        "--progress-template".to_string(),
        "download:PROGRESS %(progress)j".to_string(),
    ]);
    if let Some(file) = cookie {
        args.push("--cookies".into());
        args.push(file.display().to_string());
    }
    args.push(url.to_string());
    args
}

/// Returns immediately; progress arrives through `dl://progress` / `dl://log` / `dl://done`.
#[tauri::command]
pub fn start_download(
    app: AppHandle,
    tasks: State<'_, Tasks>,
    task_id: String,
    url: String,
    use_cookies: bool,
) -> Result<(), String> {
    let exe = ytdlp::find_tool("yt-dlp").ok_or_else(|| "E_NO_YTDLP".to_string())?;

    let config = config::config_location(&app);
    let cookie = cookies::cookie_file_for(&url, use_cookies);
    let mut cmd = Command::new(exe);
    cmd.args(download_args(config.as_deref(), &url, cookie.as_deref()));
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    ytdlp::hide_window(&mut cmd);

    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(err) => return Err(format!("E_SPAWN_FAILED|{err}")),
    };
    let (stdout, stderr) = match (child.stdout.take(), child.stderr.take()) {
        (Some(stdout), Some(stderr)) => (stdout, stderr),
        _ => {
            let _ = child.kill();
            return Err("E_SPAWN_FAILED|pipes".to_string());
        }
    };
    match tasks.0.lock() {
        Ok(mut map) => {
            let _ = map.insert(task_id.clone(), child);
        }
        Err(_) => {
            let _ = child.kill();
            return Err("E_SPAWN_FAILED|task table".to_string());
        }
    }

    let out_path: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));

    // stderr is diagnostics only; yt-dlp writes its human-readable chatter there.
    {
        let app = app.clone();
        let task_id = task_id.clone();
        std::thread::spawn(move || {
            read_lines(BufReader::new(stderr), |line| {
                let _ = app.emit(EV_LOG, LogEvent { task_id: task_id.clone(), line });
            });
        });
    }

    // stdout owns the lifecycle: EOF means the process is gone, so the handle is reclaimed there.
    {
        let app = app.clone();
        let tasks = tasks.0.clone();
        let task_id = task_id.clone();
        let out_path = out_path.clone();
        std::thread::spawn(move || {
            read_lines(BufReader::new(stdout), |line| {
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
            });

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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// The regression this fixes: a cp936 byte ended the stream, the reader was dropped, and yt-dlp
    /// died on the closed pipe with `[Errno 22] Invalid argument`.
    #[test]
    fn a_mis_decoded_line_does_not_end_the_stream() {
        let mut raw = b"\xD6\xD0\xCE\xC4\n".to_vec(); // 中文 in GBK, not valid UTF-8
        raw.extend_from_slice(b"PROGRESS {\"percent\": 12.5}\n");
        raw.extend_from_slice(b"[download] Destination: C:\\\xE4\xB8\xAD.mp4\n");

        let mut lines = Vec::new();
        read_lines(Cursor::new(raw), |line| lines.push(line));

        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1], "PROGRESS {\"percent\": 12.5}");
        assert_eq!(lines[2], "[download] Destination: C:\\中.mp4");
        assert_eq!(parse_progress_line(&lines[1]).and_then(|p| p.percent), Some(12.5));
    }

    #[test]
    fn crlf_is_trimmed_but_content_is_kept() {
        let mut lines = Vec::new();
        read_lines(Cursor::new(b"a\r\nb"), |line| lines.push(line));
        assert_eq!(lines, vec!["a".to_string(), "b".to_string()]);
    }
}
