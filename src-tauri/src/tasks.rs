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
use crate::plan;
use crate::logging;
use crate::proctree::ProcessTree;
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

/// A spawned download together with the job that owns its process tree.
struct TaskChild {
    child: Child,
    /// Held only for its `Drop`: closing the job terminates anything yt-dlp left running.
    _tree: Option<ProcessTree>,
}

#[derive(Default)]
pub struct Tasks(Arc<Mutex<HashMap<String, TaskChild>>>);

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
/// `overrides` is the exception — the download page's own switches, which must not touch the file.
pub fn download_args(
    config: Option<&Path>,
    url: &str,
    cookie: Option<&Path>,
    level: &str,
    overrides: &plan::Overrides,
) -> Vec<String> {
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
    args.extend(verbosity(level).iter().map(|flag| flag.to_string()));
    if let Some(file) = cookie {
        args.push("--cookies".into());
        args.push(file.display().to_string());
    }
    // After the config, before the URL: yt-dlp keeps the last occurrence, so anything typed on the
    // page beats the file the panel wrote.
    args.extend(overrides.args());
    args.push(url.to_string());
    args
}

/// yt-dlp has no `--log-level`, so the four steps the log page offers are these flags.
///
/// Both quiet steps ask for `--progress` back: `-q` sets `noprogress` (`__init__.py:854`), and the
/// progress the GUI draws comes from the `PROGRESS {...}` line that switch turns off. Without the
/// extra flag a quiet download would look stuck and log nothing.
fn verbosity(level: &str) -> &'static [&'static str] {
    match level {
        "debug" => &["-v"],
        "warn" => &["-q", "--progress"],
        "error" => &["-q", "--no-warnings", "--progress"],
        _ => &[],
    }
}

/// What yt-dlp's own output says about the run, collected so the `used` line can be written when
/// the process ends. Every method takes one line and only updates counters, which keeps it a pure
/// unit a test can feed a recorded stderr.
#[derive(Default, Debug, PartialEq)]
pub struct StreamNotes {
    /// The format yt-dlp actually chose, from `Downloading 1 format(s): 137+140`.
    pub format: Option<String>,
    /// yt-dlp refused the requested format and picked another one.
    pub fell_back: bool,
    /// SponsorBlock sections it acted on.
    pub segments: usize,
}

impl StreamNotes {
    pub fn observe(&mut self, line: &str) {
        const CHOSEN: &str = "Downloading 1 format(s): ";
        if let Some(at) = line.find(CHOSEN) {
            self.format = Some(line[at + CHOSEN.len()..].trim().to_string());
        }
        // The sentence yt-dlp prints when the requested selector matches nothing.
        if line.contains("Requested format is not available") {
            self.fell_back = true;
        }
        if line.contains("SponsorBlock") && (line.contains("Deleting") || line.contains("Removing")) {
            self.segments += 1;
        }
    }

    /// The `used` line: what ran, and whether it was what was asked for. `None` when yt-dlp never
    /// named a format, so an interrupted run does not claim one.
    pub fn summary(&self) -> Option<String> {
        let format = self.format.as_ref()?;
        Some(if self.fell_back {
            format!("format={format} (fell back from the requested one)")
        } else {
            format!("format={format}")
        })
    }
}

/// The `-f` line the panel wrote into the config, read back for the log.
///
/// This exists because the panel took `-f` off the command line: the argv line shows
/// `--config-locations` and nothing else, so without this read the log could not say what format
/// was actually asked for.
fn format_option(config: Option<&Path>) -> Option<String> {
    let bytes = std::fs::read(config?).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    text.lines()
        .map(str::trim)
        .find(|line| line.starts_with("-f "))
        .map(str::to_string)
}

/// Returns immediately; progress arrives through `dl://progress` / `dl://log` / `dl://done`.
///
/// `format`, `extra_args` and `ignore_archive` are the download page's per-URL switches. They are
/// optional on the wire so a retry from an older task record still starts.
#[tauri::command]
pub fn start_download(
    app: AppHandle,
    tasks: State<'_, Tasks>,
    task_id: String,
    url: String,
    use_cookies: bool,
    log_level: String,
    format: Option<String>,
    extra_args: Option<Vec<String>>,
    ignore_archive: Option<bool>,
) -> Result<(), String> {
    let exe = ytdlp::find_tool("yt-dlp").ok_or_else(|| "E_NO_YTDLP".to_string())?;

    let overrides = plan::Overrides {
        format: format.filter(|value| !value.trim().is_empty()),
        extra_args: extra_args.unwrap_or_default(),
        ignore_archive: ignore_archive.unwrap_or(false),
    };

    let config = config::config_location(&app);
    let cookie = cookies::cookie_file_for(&url, use_cookies);
    let args = download_args(config.as_deref(), &url, cookie.as_deref(), &log_level, &overrides);

    log::info!(target: "task", "{task_id} start {}", logging::redact_query(&url));
    if overrides.ignore_archive {
        log::info!(target: "task", "{task_id} archive off (this run only)");
    }
    match overrides.explicit_format() {
        Some(expr) => log::info!(target: "task", "{task_id} format {expr} (temporary)"),
        None => {
            if let Some(expr) = format_option(config.as_deref()) {
                log::info!(target: "task", "{task_id} format {expr}");
            }
        }
    }
    log::info!(target: "task", "{task_id} argv {}", logging::redact_argv(&args));

    let mut cmd = Command::new(exe);
    cmd.args(&args);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
    ytdlp::hide_window(&mut cmd);

    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(err) => {
            log::error!(target: "task", "{task_id} spawn failed: {err}");
            return Err(format!("E_SPAWN_FAILED|{err}"));
        }
    };
    let (stdout, stderr) = match (child.stdout.take(), child.stderr.take()) {
        (Some(stdout), Some(stderr)) => (stdout, stderr),
        _ => {
            let _ = child.kill();
            return Err("E_SPAWN_FAILED|pipes".to_string());
        }
    };
    let tree = ProcessTree::attach(&child);
    match tasks.0.lock() {
        Ok(mut map) => {
            let _ = map.insert(task_id.clone(), TaskChild { child, _tree: tree });
        }
        Err(_) => {
            let _ = child.kill();
            return Err("E_SPAWN_FAILED|task table".to_string());
        }
    }

    let out_path: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let notes = Arc::new(Mutex::new(StreamNotes::default()));
    let started = std::time::Instant::now();

    // stderr is where yt-dlp says what it did; it goes to the log file verbatim as well as to the
    // panel, and the notes it feeds are what let the `used` line name the format that ran.
    {
        let app = app.clone();
        let task_id = task_id.clone();
        let notes = notes.clone();
        std::thread::spawn(move || {
            read_lines(BufReader::new(stderr), |line| {
                logging::ytdlp_line(&task_id, &line);
                if let Ok(mut note) = notes.lock() {
                    note.observe(&line);
                }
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
        let notes = notes.clone();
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
            // Dropping the entry closes the job, so a merge step left behind cannot outlive the task.
            let code = child
                .map(|mut entry| entry.child.wait().ok().and_then(|s| s.code()).unwrap_or(-1))
                .unwrap_or(-1);
            let out = out_path.lock().ok().and_then(|slot| slot.clone());
            if let Ok(note) = notes.lock() {
                if let Some(text) = note.summary() {
                    log::info!(target: "task", "{task_id} used {text}");
                }
                if note.segments > 0 {
                    log::info!(target: "task", "{task_id} sponsor removed={}", note.segments);
                }
            }
            let elapsed = started.elapsed().as_secs_f64();
            let path = out.as_deref().unwrap_or("");
            if code == 0 {
                log::info!(target: "task", "{task_id} done code={code} elapsed={elapsed:.1}s out={path:?}");
            } else {
                log::warn!(target: "task", "{task_id} done code={code} elapsed={elapsed:.1}s out={path:?}");
            }
            let _ = app.emit(EV_DONE, DoneEvent { task_id, code, out_path: out });
        });
    }

    Ok(())
}

#[tauri::command]
pub fn cancel(tasks: State<'_, Tasks>, task_id: String) -> Result<(), String> {
    log::info!(target: "task", "{task_id} cancel");
    let mut map = tasks.0.lock().map_err(|_| "E_CANCELLED|task table".to_string())?;
    match map.get_mut(&task_id) {
        // yt-dlp keeps the `.part` file, so a later run resumes instead of restarting.
        Some(entry) => entry.child.kill().map_err(|e| format!("E_CANCELLED|{e}")),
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

    /// The per-URL switches land after the config and before the URL: yt-dlp resolves in that
    /// order, so what the page offers beats what the file says, and the URL stays last.
    #[test]
    fn overrides_are_appended_before_the_url() {
        let overrides = plan::Overrides {
            format: Some("bv*[height<=720]+ba".to_string()),
            extra_args: vec!["--no-write-subs".to_string()],
            ignore_archive: true,
        };
        let args = download_args(
            Some(Path::new("C:\\conf.ini")),
            "https://example.com/v",
            Some(Path::new("C:\\c.txt")),
            "info",
            &overrides,
        );
        let tail: Vec<&str> = args[args.len() - 6..].iter().map(String::as_str).collect();
        assert_eq!(
            tail,
            vec![
                "-f",
                "bv*[height<=720]+ba",
                "--no-write-subs",
                "--no-download-archive",
                "--no-break-on-existing",
                "https://example.com/v",
            ]
        );
        assert_eq!(args.first().map(String::as_str), Some("--ignore-config"));
    }
}
