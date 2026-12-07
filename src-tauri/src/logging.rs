//! File logging: `Logs/gui/gui-YYYY-MM-DD.log` and `Logs/yt-dlp/yt-dlp-YYYY-MM-DD.log`, one file
//! per day, seven days kept.
//!
//! Level filtering deliberately reads the global `max_level` on every record instead of caching a
//! copy: that atomic is what the Debug switch flips at runtime, and a cached copy would keep
//! dropping Debug lines after the switch was turned on.

use log::{Level, LevelFilter, Log, Metadata, Record};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use time::format_description::FormatItem;
use time::macros::format_description;
use time::{Date, Duration, OffsetDateTime};

pub const GUI_DIR: &str = "gui";
pub const YTDLP_DIR: &str = "yt-dlp";
const GUI_STEM: &str = "gui";
const YTDLP_STEM: &str = "yt-dlp";
const KEEP_DAYS: i64 = 7;

const DAY: &[FormatItem<'static>] = format_description!("[year]-[month]-[day]");
const STAMP: &[FormatItem<'static>] =
    format_description!("[year]-[month]-[day] [hour]:[minute]:[second].[subsecond digits:3]");

/// Local time, falling back to UTC where the platform will not report an offset. A wrong-hour
/// timestamp is still better than no line at all.
pub fn now() -> OffsetDateTime {
    OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc())
}

struct Sink {
    day: String,
    file: File,
}

pub struct FileLogger {
    dir: PathBuf,
    sink: Mutex<Option<Sink>>,
}

impl Log for FileLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= log::max_level()
    }

    fn log(&self, record: &Record) {
        if !self.enabled(record.metadata()) || is_event_loop_noise(record) {
            return;
        }
        let now = now();
        let (Ok(day), Ok(stamp)) = (now.format(DAY), now.format(STAMP)) else {
            return;
        };
        let line = format!(
            "{} {:<5} {:<7} {}\n",
            stamp,
            label(record.level()),
            record.target(),
            record.args()
        );
        append(&self.dir, GUI_STEM, &day, &line, &self.sink);
    }

    fn flush(&self) {}
}

fn label(level: Level) -> &'static str {
    match level {
        Level::Error => "ERROR",
        Level::Warn => "WARN",
        Level::Info => "INFO",
        Level::Debug => "DEBUG",
        Level::Trace => "TRACE",
    }
}

/// tao's Windows event loop corrects its own state machine every time the window regains focus and
/// narrates it in two debug lines. Upstream (tauri#8494, fixed by winit#2767) calls them harmless;
/// they only add noise at the debug level, which is exactly the level someone turns on to
/// investigate something else. Matched on target *and* level so a real tao error still lands.
fn is_event_loop_noise(record: &Record<'_>) -> bool {
    record.level() == Level::Debug
        && record.target() == "tao::platform_impl::platform::event_loop::runner"
}

static ROOT: OnceLock<PathBuf> = OnceLock::new();
static YTDLP_SINK: Mutex<Option<Sink>> = Mutex::new(None);

/// One line of yt-dlp's own output. Written verbatim — the only things added are a timestamp, a
/// level marker and the task id, so the file can be pasted into an upstream issue unchanged.
pub fn ytdlp_line(task: &str, raw: &str) {
    let Some(root) = ROOT.get() else {
        return;
    };
    let now = now();
    let (Ok(day), Ok(stamp)) = (now.format(DAY), now.format(STAMP)) else {
        return;
    };
    let line = format!("{stamp} {:<5} {task:<8} {raw}\n", level_of(raw));
    append(&root.join(YTDLP_DIR), YTDLP_STEM, &day, &line, &YTDLP_SINK);
}

/// yt-dlp speaks its own levels: `ERROR:` / `WARNING:` prefixes, `[debug]` markers when
/// `--verbose` is on. The text itself is never rewritten to match.
fn level_of(raw: &str) -> &'static str {
    let trimmed = raw.trim_start();
    if trimmed.starts_with("ERROR:") {
        "ERROR"
    } else if trimmed.starts_with("WARNING:")
        || trimmed.contains("Warning: ")
        || trimmed.contains("[warning]")
    {
        "WARN"
    } else if trimmed.contains("[debug]") {
        "DEBUG"
    } else {
        "INFO"
    }
}

/// Appends one line, opening the day's file on first write and on every date change. A failure
/// drops the line rather than the caller: nothing about logging may break a download.
fn append(dir: &Path, stem: &str, day: &str, line: &str, sink: &Mutex<Option<Sink>>) {
    let Ok(mut guard) = sink.lock() else {
        return;
    };
    let rotate = match guard.as_ref() {
        Some(current) => current.day != day,
        None => true,
    };
    if rotate {
        // The folder can disappear under a running app (a user clearing it out).
        if fs::create_dir_all(dir).is_err() {
            return;
        }
        let path = dir.join(format!("{stem}-{day}.log"));
        let Ok(file) = OpenOptions::new().create(true).append(true).open(&path) else {
            return;
        };
        *guard = Some(Sink {
            day: day.to_string(),
            file,
        });
    }
    if let Some(current) = guard.as_mut() {
        let _ = current.file.write_all(line.as_bytes());
    }
}

/// Returns false when there is nowhere to write; the app then runs without file logging rather
/// than failing to start over a log folder.
pub fn init(root: Option<PathBuf>) -> bool {
    let Some(root) = root else {
        return false;
    };
    let dir = root.join(GUI_DIR);
    if fs::create_dir_all(&dir).is_err() {
        return false;
    }
    let today = now().date();
    purge(&dir, GUI_STEM, today);
    let ytdlp = root.join(YTDLP_DIR);
    if fs::create_dir_all(&ytdlp).is_ok() {
        purge(&ytdlp, YTDLP_STEM, today);
    }
    let logger = Box::new(FileLogger {
        dir,
        sink: Mutex::new(None),
    });
    if log::set_boxed_logger(logger).is_err() {
        return false;
    }
    log::set_max_level(LevelFilter::Info);
    let _ = ROOT.set(root);
    true
}

/// The four steps the log page offers. Takes effect on the next record: `set_max_level` writes the
/// atomic that `enabled()` reads, so no restart and no reopened file.
///
/// The level decides what gets *written*, not what gets shown: at `error`, info lines never reach
/// the file, and turning the level back up cannot bring that window back.
pub fn set_level(name: &str) {
    log::set_max_level(filter_for(name));
}

/// Trace is deliberately unreachable: nothing logs at it, and offering a fifth step that shows the
/// same lines as `debug` would be a lie. An unknown name falls back to `info`, which is the default.
fn filter_for(name: &str) -> LevelFilter {
    match name {
        "error" => LevelFilter::Error,
        "warn" => LevelFilter::Warn,
        "debug" => LevelFilter::Debug,
        _ => LevelFilter::Info,
    }
}

/// Today, in the same `YYYY-MM-DD` the file names carry.
pub fn today() -> String {
    now().format(DAY).unwrap_or_default()
}

/// `gui` / `yt-dlp` -> the stem their files use. `None` for anything else, so a command cannot walk
/// out of `Logs/` by naming its own directory.
fn stem_of(kind: &str) -> Option<&'static str> {
    match kind {
        GUI_DIR => Some(GUI_STEM),
        YTDLP_DIR => Some(YTDLP_STEM),
        _ => None,
    }
}

/// The file for one kind and one day. The date is re-parsed rather than trusted: it arrives from the
/// front end, and `..` is a valid directory name.
pub fn path_of(root: &Path, kind: &str, date: &str) -> Option<PathBuf> {
    let stem = stem_of(kind)?;
    Date::parse(date, DAY).ok()?;
    Some(root.join(kind).join(format!("{stem}-{date}.log")))
}

/// Days that still have a file, newest first. Same source as `purge`, so the dropdown cannot offer a
/// day whose file is already gone.
pub fn dates(root: &Path, kind: &str) -> Vec<String> {
    let Some(stem) = stem_of(kind) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(root.join(kind)) else {
        return Vec::new();
    };
    let mut found: Vec<Date> = entries
        .flatten()
        .filter_map(|entry| {
            entry
                .file_name()
                .to_str()
                .and_then(|name| date_of(name, stem))
        })
        .collect();
    found.sort_unstable_by(|a, b| b.cmp(a));
    found
        .iter()
        .filter_map(|date| date.format(DAY).ok())
        .collect()
}

/// The last `lines` lines of one file, oldest first.
///
/// Read backwards in blocks instead of loading the file: a busy day is a few megabytes, and the
/// page wants the bottom of it once a second. A fragment at the cut is dropped rather than shown as
/// a line — it is not one.
pub fn tail(path: &Path, lines: usize) -> Vec<String> {
    if lines == 0 {
        return Vec::new();
    }
    let Ok(mut file) = File::open(path) else {
        return Vec::new();
    };
    let Ok(end) = file.seek(SeekFrom::End(0)) else {
        return Vec::new();
    };
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk = vec![0u8; 8192];
    let mut offset = end;
    while offset > 0 {
        let take = offset.min(chunk.len() as u64) as usize;
        offset -= take as u64;
        if file.seek(SeekFrom::Start(offset)).is_err() || file.read_exact(&mut chunk[..take]).is_err() {
            return Vec::new();
        }
        let mut piece = Vec::with_capacity(take + buffer.len());
        piece.extend_from_slice(&chunk[..take]);
        piece.extend_from_slice(&buffer);
        buffer = piece;
        // One newline more than asked for, so the line at the cut is known to be whole.
        if buffer.iter().filter(|byte| **byte == b'\n').count() > lines {
            break;
        }
    }
    let text = String::from_utf8_lossy(&buffer);
    let mut out: Vec<String> = text.lines().map(str::to_string).collect();
    if offset > 0 && !out.is_empty() {
        out.remove(0);
    }
    let excess = out.len().saturating_sub(lines);
    out.drain(..excess);
    out
}

/// Drops files older than `KEEP_DAYS`. A name that does not parse is left alone — it is not ours.
pub fn purge(dir: &Path, stem: &str, today: Date) {
    let Some(cutoff) = today.checked_sub(Duration::days(KEEP_DAYS)) else {
        return;
    };
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let Some(date) = date_of(name, stem) else {
            continue;
        };
        // KEEP_DAYS counts today, so the cutoff day itself is the first one that has to go.
        if date <= cutoff {
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// `gui-2026-12-06.log` → `2026-12-06`.
pub fn date_of(file_name: &str, stem: &str) -> Option<Date> {
    let rest = file_name.strip_prefix(stem)?.strip_prefix('-')?;
    Date::parse(rest.strip_suffix(".log")?, DAY).ok()
}

const KEPT_QUERY: [&str; 5] = ["v", "list", "index", "t", "si"];

/// `http://user:pass@host:port` keeps the host and port, drops the credentials. yt-dlp echoes the
/// proxy verbatim into stderr, so those would otherwise reach the log.
pub fn redact_userinfo(value: &str) -> String {
    let Some(scheme_end) = value.find("://") else {
        return value.to_string();
    };
    let after = scheme_end + 3;
    let rest = &value[after..];
    let authority_end = rest
        .find(|c| c == '/' || c == '?' || c == '#')
        .map(|i| after + i)
        .unwrap_or(value.len());
    let authority = &value[after..authority_end];
    let Some(at) = authority.rfind('@') else {
        return value.to_string();
    };
    format!(
        "{}***:***@{}{}",
        &value[..after],
        &authority[at + 1..],
        &value[authority_end..]
    )
}

/// Signature and token parameters carry credentials on some sites; only the keys that identify
/// the video stay readable.
pub fn redact_query(url: &str) -> String {
    let Some(question) = url.find('?') else {
        return url.to_string();
    };
    let (head, tail) = url.split_at(question + 1);
    let end = tail.find('#').unwrap_or(tail.len());
    let (query, fragment) = tail.split_at(end);
    let pairs: Vec<String> = query
        .split('&')
        .map(|pair| match pair.split_once('=') {
            Some((key, value)) if !value.is_empty() && !KEPT_QUERY.contains(&key) => {
                format!("{key}=***")
            }
            _ => pair.to_string(),
        })
        .collect();
    format!("{head}{}{fragment}", pairs.join("&"))
}

/// The command line as one log line. `--proxy` gets userinfo treatment because yt-dlp echoes it;
/// a URL gets its query redacted for the same reason.
pub fn redact_argv(args: &[String]) -> String {
    let mut out: Vec<String> = Vec::with_capacity(args.len());
    let mut previous = "";
    for arg in args {
        let rendered = if previous == "--proxy" {
            redact_userinfo(arg)
        } else if arg.starts_with("http://") || arg.starts_with("https://") {
            redact_query(&redact_userinfo(arg))
        } else {
            arg.clone()
        };
        out.push(quote_if_spaced(&rendered));
        previous = arg.as_str();
    }
    out.join(" ")
}

fn quote_if_spaced(value: &str) -> String {
    if value.contains(' ') {
        format!("\"{value}\"")
    } else {
        value.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use time::macros::date;

    #[test]
    fn the_four_steps_map_to_filters_and_anything_else_is_info() {
        assert_eq!(filter_for("error"), LevelFilter::Error);
        assert_eq!(filter_for("warn"), LevelFilter::Warn);
        assert_eq!(filter_for("info"), LevelFilter::Info);
        assert_eq!(filter_for("debug"), LevelFilter::Debug);
        assert_eq!(filter_for("trace"), LevelFilter::Info);
    }

    #[test]
    fn only_tao_event_loop_debug_lines_are_dropped() {
        const RUNNER: &str = "tao::platform_impl::platform::event_loop::runner";
        macro_rules! dropped {
            ($target:expr, $level:expr) => {{
                let record = Record::builder()
                    .args(format_args!("NewEvents emitted without explicit RedrawEventsCleared"))
                    .level($level)
                    .target($target)
                    .build();
                is_event_loop_noise(&record)
            }};
        }

        assert!(dropped!(RUNNER, Level::Debug));
        // A real failure from the same module still has to reach the file.
        assert!(!dropped!(RUNNER, Level::Error));
        assert!(!dropped!("tao::window", Level::Debug));
        assert!(!dropped!("app", Level::Debug));
    }

    #[test]
    fn the_tail_is_the_last_lines_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gui-2026-12-06.log");
        let text: String = (1..=100).map(|n| format!("line {n}\n")).collect();
        fs::write(&path, text).unwrap();

        assert_eq!(tail(&path, 3), vec!["line 98", "line 99", "line 100"]);
        // More than the file holds: the whole file, not an error.
        assert_eq!(tail(&path, 500).len(), 100);
        assert_eq!(tail(&path, 500)[0], "line 1");
        assert!(tail(&path, 0).is_empty());
    }

    #[test]
    fn a_tail_wider_than_one_block_starts_on_a_whole_line() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("gui-2026-12-06.log");
        // Every line is long enough that 200 of them overflow the 8 KiB block.
        let text: String = (0..200).map(|n| format!("{n:0>200}\n")).collect();
        fs::write(&path, text).unwrap();

        let out = tail(&path, 5);
        assert_eq!(out.len(), 5);
        assert_eq!(out[4], format!("{:0>200}", 199));
        assert_eq!(out[0], format!("{:0>200}", 195));
    }

    #[test]
    fn a_missing_file_has_no_tail() {
        let dir = tempfile::tempdir().unwrap();
        assert!(tail(&dir.path().join("nope.log"), 10).is_empty());
    }

    #[test]
    fn the_date_list_is_newest_first_and_ignores_foreign_names() {
        let dir = tempfile::tempdir().unwrap();
        let gui = dir.path().join(GUI_DIR);
        fs::create_dir_all(&gui).unwrap();
        for name in ["gui-2026-12-05.log", "gui-2026-12-07.log", "gui.log"] {
            fs::write(gui.join(name), b"x").unwrap();
        }

        assert_eq!(dates(dir.path(), GUI_DIR), vec!["2026-12-07", "2026-12-05"]);
        assert!(dates(dir.path(), "elsewhere").is_empty());
    }

    #[test]
    fn a_date_from_the_front_end_cannot_point_outside_the_logs() {
        let root = Path::new("/logs");
        assert_eq!(
            path_of(root, YTDLP_DIR, "2026-12-06"),
            Some(root.join(YTDLP_DIR).join("yt-dlp-2026-12-06.log"))
        );
        assert_eq!(path_of(root, GUI_DIR, "../../etc/passwd"), None);
        assert_eq!(path_of(root, "..", "2026-12-06"), None);
    }

    #[test]
    fn a_log_name_parses_back_to_its_date() {
        assert_eq!(
            date_of("gui-2026-12-06.log", "gui"),
            Some(date!(2026-12-06))
        );
        assert_eq!(
            date_of("yt-dlp-2025-01-31.log", "yt-dlp"),
            Some(date!(2025-01-31))
        );
    }

    #[test]
    fn other_names_are_not_ours() {
        assert_eq!(date_of("gui.log", "gui"), None);
        assert_eq!(date_of("gui-2026-12-06.txt", "gui"), None);
        assert_eq!(date_of("yt-dlp-2026-12-06.log", "gui"), None);
        assert_eq!(date_of("gui-2026-13-40.log", "gui"), None);
    }

    #[test]
    fn old_files_go_and_recent_ones_stay() {
        let root = tempfile::tempdir().unwrap();
        let today = date!(2026-12-06);
        for name in [
            "gui-2026-12-06.log",
            "gui-2026-11-30.log",
            "gui-2026-11-29.log",
            "gui-2026-11-28.log",
            "notes.txt",
        ] {
            fs::write(root.path().join(name), b"x").unwrap();
        }

        purge(root.path(), "gui", today);

        assert!(root.path().join("gui-2026-12-06.log").exists());
        assert!(root.path().join("gui-2026-11-30.log").exists());
        // KEEP_DAYS counts today, so today - 7 is already the eighth file and has to go.
        assert!(!root.path().join("gui-2026-11-29.log").exists());
        assert!(!root.path().join("gui-2026-11-28.log").exists());
        assert!(root.path().join("notes.txt").exists());
    }

    #[test]
    fn purge_leaves_another_stems_files_alone() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("yt-dlp-2020-01-01.log"), b"x").unwrap();

        purge(root.path(), "gui", date!(2026-12-06));

        assert!(root.path().join("yt-dlp-2020-01-01.log").exists());
    }

    #[test]
    fn level_markers_follow_ytdlp_but_the_text_does_not_change() {
        assert_eq!(level_of("ERROR: unable to download"), "ERROR");
        assert_eq!(level_of("WARNING: falling back"), "WARN");
        assert_eq!(level_of("[youtube] abc: Warning: throttled"), "WARN");
        assert_eq!(level_of("[debug] Command-line config: []"), "DEBUG");
        assert_eq!(level_of("[download] 100% of 42.11MiB"), "INFO");
    }

    #[test]
    fn proxy_credentials_are_dropped_but_the_host_survives() {
        assert_eq!(
            redact_userinfo("http://alice:s3cret@127.0.0.1:7890"),
            "http://***:***@127.0.0.1:7890"
        );
        assert_eq!(
            redact_userinfo("socks5://alice:s3cret@proxy.local:1080/"),
            "socks5://***:***@proxy.local:1080/"
        );
        assert_eq!(
            redact_userinfo("http://127.0.0.1:7890"),
            "http://127.0.0.1:7890"
        );
        assert_eq!(redact_userinfo("127.0.0.1:7890"), "127.0.0.1:7890");
    }

    #[test]
    fn query_values_are_masked_except_the_video_identity() {
        assert_eq!(
            redact_query("https://www.youtube.com/watch?v=abc123&token=deadbeef&index=2"),
            "https://www.youtube.com/watch?v=abc123&token=***&index=2"
        );
        assert_eq!(
            redact_query("https://example.com/s?q=a+b#frag"),
            "https://example.com/s?q=***#frag"
        );
        assert_eq!(
            redact_query("https://example.com/no-query"),
            "https://example.com/no-query"
        );
    }

    #[test]
    fn argv_redacts_only_the_arguments_that_need_it() {
        let args: Vec<String> = [
            "--ignore-config",
            "--proxy",
            "http://alice:s3cret@127.0.0.1:7890",
            "--cookies",
            r"C:\Users\me\Data\Cookies\youtube.com_cookies.txt",
            "https://www.youtube.com/watch?v=abc123&token=deadbeef",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();

        let line = redact_argv(&args);

        assert!(
            line.contains("--proxy http://***:***@127.0.0.1:7890"),
            "{line}"
        );
        assert!(line.contains("token=***"), "{line}");
        assert!(line.contains("v=abc123"), "{line}");
        assert!(!line.contains("s3cret"), "{line}");
        assert!(!line.contains("deadbeef"), "{line}");
        assert!(
            line.contains("_cookies.txt"),
            "a local path stays readable: {line}"
        );
    }

    #[test]
    fn arguments_with_spaces_get_quoted() {
        let args: Vec<String> = ["--progress-template", "download:PROGRESS %(progress)j"]
            .iter()
            .map(|s| s.to_string())
            .collect();

        assert_eq!(
            redact_argv(&args),
            "--progress-template \"download:PROGRESS %(progress)j\""
        );
    }
}
