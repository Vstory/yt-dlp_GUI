//! PATH probing and `-J` metadata parsing. No user-facing strings live here: callers map `E_*` codes.

use serde::Serialize;
use serde_json::Value;
use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::plan::{self, Plan};
use crate::{config, cookies, logging};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToolInfo {
    pub found: bool,
    /// Which executable answered: `deno`/`node` for the JS runtime slot, else the tool's own name.
    /// The UI needs it because "2.9.8" alone does not say which runtime is in use.
    pub name: Option<String>,
    pub version: Option<String>,
    pub path: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolsStatus {
    pub ytdlp: ToolInfo,
    pub ffmpeg: ToolInfo,
    pub js_runtime: ToolInfo,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub title: String,
    pub uploader: Option<String>,
    pub duration: Option<f64>,
    pub thumbnail: Option<String>,
    pub formats: Vec<FormatInfo>,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FormatInfo {
    pub format_id: String,
    pub ext: String,
    pub resolution: Option<String>,
    pub height: Option<u64>,
    pub filesize: Option<u64>,
    pub vcodec: Option<String>,
    pub acodec: Option<String>,
    pub tbr: Option<f64>,
    /// Frames per second; absent for audio-only formats and for sites that do not report it.
    pub fps: Option<f64>,
    pub note: Option<String>,
}

#[tauri::command]
pub async fn tools_status() -> ToolsStatus {
    tauri::async_runtime::spawn_blocking(collect_tools)
        .await
        .unwrap_or_else(|_| ToolsStatus {
            ytdlp: ToolInfo::missing(),
            ffmpeg: ToolInfo::missing(),
            js_runtime: ToolInfo::missing(),
        })
}

/// What one metadata read produces: the media itself, the plan the card draws, and the warnings
/// yt-dlp printed while resolving it. Warnings are part of the payload because the run succeeded —
/// a failed read reports through the error, and that is the only place the user would otherwise
/// ever see "your cookies are no longer valid".
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    pub media: MediaInfo,
    pub plan: Plan,
    pub warnings: Vec<String>,
}

#[tauri::command]
pub async fn probe(
    app: tauri::AppHandle,
    url: String,
    use_cookies: bool,
    format: Option<String>,
) -> Result<Probe, String> {
    tauri::async_runtime::spawn_blocking(move || {
        probe_url(&app, &url, use_cookies, format.as_deref())
    })
    .await
    .map_err(|e| format!("E_SPAWN_FAILED|{e}"))?
}

pub fn collect_tools() -> ToolsStatus {
    let ytdlp = match find_tool("yt-dlp") {
        Some(exe) => ToolInfo::found_at("yt-dlp", &exe, version_of(&exe, &["--version"]).as_deref()),
        None => ToolInfo::missing(),
    };
    let ffmpeg = match find_tool("ffmpeg") {
        Some(exe) => {
            let version = version_of(&exe, &["-version"])
                .as_deref()
                .and_then(|v| clean_version(v, "ffmpeg version "));
            ToolInfo::found_at("ffmpeg", &exe, version.as_deref())
        }
        None => ToolInfo::missing(),
    };
    // Deno first: yt-dlp's JS runtime for YouTube signatures prefers it over Node. `name` carries
    // which one won, because the version alone (2.9.8 vs v22.11.0) is not a reliable tell for users.
    let js_runtime = [("deno", "deno "), ("node", "")]
        .into_iter()
        .find_map(|(name, prefix)| {
            let exe = find_tool(name)?;
            let version = version_of(&exe, &["--version"])
                .as_deref()
                .and_then(|v| clean_version(v, prefix));
            Some(ToolInfo::found_at(name, &exe, version.as_deref()))
        })
        .unwrap_or_else(ToolInfo::missing);

    ToolsStatus { ytdlp, ffmpeg, js_runtime }
}

/// Startup report: one line per tool, so a missing ffmpeg shows up in the log even when nobody
/// looked at the status bar.
pub fn log_tools() {
    let status = collect_tools();
    report_tool("yt-dlp", &status.ytdlp, true);
    report_tool("ffmpeg", &status.ffmpeg, true);
    report_tool("js runtime", &status.js_runtime, false);
}

fn report_tool(slot: &str, info: &ToolInfo, required: bool) {
    if !info.found {
        if required {
            log::warn!(target: "tool", "{slot} not found on PATH");
        } else {
            log::info!(target: "tool", "{slot} not found on PATH (optional)");
        }
        return;
    }
    log::info!(
        target: "tool",
        "{} {} {}",
        info.name.as_deref().unwrap_or(slot),
        info.version.as_deref().unwrap_or("unknown"),
        info.path.as_deref().unwrap_or("")
    );
}

impl ToolInfo {
    fn missing() -> Self {
        Self { found: false, name: None, version: None, path: None }
    }

    fn found_at(name: &str, exe: &Path, version: Option<&str>) -> Self {
        Self {
            found: true,
            name: Some(name.to_string()),
            version: version.map(str::to_string),
            path: Some(exe.display().to_string()),
        }
    }
}

/// Reads metadata, then asks yt-dlp what the config would make of it.
///
/// Two runs, for a reason: the read must not fail because of a download preference. `-f`, `-x` and
/// the rest describe what to *save*, and a `-f` that matches nothing on this particular video used
/// to cost the user the title as well. So the read carries only what decides whether the request
/// can reach the site (proxy, headers, address family, timeout) plus the cookie; the plan is then
/// computed from the dump with the full config, offline.
///
/// `--no-warnings` is deliberately *not* passed: a probe that fails over cookies or signatures
/// usually says so at warning level, and those lines are returned with a successful read too.
pub fn probe_url(
    app: &tauri::AppHandle,
    url: &str,
    use_cookies: bool,
    format: Option<&str>,
) -> Result<Probe, String> {
    let exe = find_tool("yt-dlp").ok_or_else(|| "E_NO_YTDLP".to_string())?;
    let conf = config::config_location(app);
    let conf_text = conf
        .as_deref()
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default();
    let network = plan::network_args(&conf_text);
    let cookie = cookies::cookie_file_for(url, use_cookies);
    let expr = format.map(str::trim).filter(|value| !value.is_empty());

    let mut attempt = run_dump(&exe, url, &network, cookie.as_deref(), expr)
        .map_err(|e| format!("E_SPAWN_FAILED|{e}"))?;
    log_stream(&attempt.stderr);
    let mut warnings = collect_warnings(&attempt.stderr);

    // A temporary `-f` this video cannot satisfy is worth a second look, not a dead end: drop it and
    // the same read succeeds, so the page can show the media and name the expression that lost.
    let mut rejected = None;
    if !attempt.status.success()
        && expr.is_some()
        && String::from_utf8_lossy(&attempt.stderr).contains("Requested format is not available")
    {
        rejected = expr.map(str::to_string);
        attempt = run_dump(&exe, url, &network, cookie.as_deref(), None)
            .map_err(|e| format!("E_SPAWN_FAILED|{e}"))?;
        log_stream(&attempt.stderr);
        for line in collect_warnings(&attempt.stderr) {
            if !warnings.contains(&line) {
                warnings.push(line);
            }
        }
    }
    if !attempt.status.success() {
        log_stream(&attempt.stdout);
        return Err(format!("E_PROBE_FAILED|{}", exit_detail(&attempt)));
    }

    let stdout = String::from_utf8_lossy(&attempt.stdout).into_owned();
    // The head of stdout is what tells the failure shapes apart, so it travels with the error.
    let media = parse_probe_json(&stdout)
        .map_err(|e| format!("{e}|stdout started with: {}", head(&stdout, 300)))?;

    let dump = TempDump::write(config::cache_dir().as_deref(), &stdout)?;
    let extra: Vec<String> = match (&rejected, expr) {
        (None, Some(value)) => vec!["-f".to_string(), value.to_string()],
        _ => Vec::new(),
    };
    let mut plan = plan::compute(&dump.path, conf.as_deref(), &extra, rejected.clone()).unwrap_or_else(|err| {
        // The card is worth less than the media: a plan that cannot be computed leaves the rows
        // empty instead of failing the read that already succeeded.
        log::warn!(target: "probe", "plan unavailable: {err}");
        Plan { rejected_format: rejected.clone(), ..Plan::default() }
    });
    let value: Value = serde_json::from_str(&stdout).unwrap_or(Value::Null);
    let (subs, auto_subs) = plan::subtitle_selection(&conf_text, &value);
    plan.subs = subs;
    plan.auto_subs = auto_subs;

    warnings.truncate(20);
    Ok(Probe { media, plan, warnings })
}

/// One `-J` invocation. Kept apart so the retry above reads as the same command twice.
fn run_dump(
    exe: &Path,
    url: &str,
    network: &[String],
    cookie: Option<&Path>,
    format: Option<&str>,
) -> std::io::Result<std::process::Output> {
    let mut cmd = Command::new(exe);
    // `--ignore-config` keeps the user's own `yt-dlp` config out of this: the GUI's panel is the
    // only source of preferences, so a proxy set there must be the one used here.
    cmd.arg("--ignore-config");
    cmd.args(network);
    if let Some(file) = cookie {
        cmd.arg("--cookies").arg(file);
    }
    if let Some(expr) = format {
        cmd.arg("-f").arg(expr);
    }
    // `--encoding` pins the JSON as UTF-8; a zh-CN Windows would otherwise emit cp936 and every
    // non-ASCII title would arrive as replacement characters.
    cmd.args(["-J", "--no-playlist", "--encoding", "utf-8"]);
    cmd.arg(url);
    log::info!(target: "probe", "yt-dlp -J {}", logging::redact_query(url));
    hide_window(&mut cmd);
    cmd.output()
}

/// A `-J` dump on disk, deleted when the read ends. `--load-info-json` needs a path, not a pipe.
struct TempDump {
    path: PathBuf,
}

impl TempDump {
    /// `dir` is `Data/Cache` when it could be created; the system temp folder is the fallback, so a
    /// read-only install still gets a working plan instead of no card at all.
    fn write(dir: Option<&Path>, text: &str) -> Result<Self, String> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = dir.map(Path::to_path_buf).unwrap_or_else(env::temp_dir);
        let name = format!("{}{}-{stamp}.json", config::PROBE_PREFIX, std::process::id());
        let path = dir.join(name);
        std::fs::write(&path, text.as_bytes()).map_err(|e| format!("E_TEMP_FAILED|{e}"))?;
        Ok(Self { path })
    }
}

impl Drop for TempDump {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// The `WARNING:` / `ERROR:` lines of one run, deduplicated: yt-dlp repeats a cookie complaint once
/// per format it tries, and four identical rows would bury everything else.
fn collect_warnings(raw: &[u8]) -> Vec<String> {
    let text = String::from_utf8_lossy(raw);
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if (line.starts_with("WARNING:") || line.starts_with("ERROR:")) && !out.iter().any(|seen| seen == line) {
            out.push(line.to_string());
        }
    }
    out
}

/// yt-dlp writes its own diagnostics to stderr, including on the runs that succeed. Verbatim, one
/// line each, so the log page shows the same text a user would get from a shell.
fn log_stream(raw: &[u8]) {
    let text = String::from_utf8_lossy(raw);
    for line in text.lines() {
        if !line.trim().is_empty() {
            logging::ytdlp_line("probe", line);
        }
    }
}


/// yt-dlp explains itself on stderr; when it stays silent the stdout tail is all that is left.
fn exit_detail(out: &std::process::Output) -> String {
    let stderr = tail(&out.stderr, 20);
    if !stderr.trim().is_empty() {
        return stderr;
    }
    let stdout = tail(&out.stdout, 20);
    if stdout.trim().is_empty() {
        return "yt-dlp exited non-zero without output".to_string();
    }
    stdout
}

/// First `chars` characters on one line, so a 300-char window fits in a log row.
fn head(text: &str, chars: usize) -> String {
    text.chars().take(chars).collect::<String>().replace('\n', " ")
}

/// Pure JSON → structs so the shape can be unit-tested against a recorded `-J` dump, without network.
pub fn parse_probe_json(raw: &str) -> Result<MediaInfo, String> {
    let v: Value = serde_json::from_str(raw).map_err(|e| format!("E_PROBE_FAILED|{e}"))?;
    let formats = v
        .get("formats")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(parse_format).collect())
        .unwrap_or_default();

    Ok(MediaInfo {
        title: str_field(&v, "title").unwrap_or_default(),
        uploader: str_field(&v, "uploader").or_else(|| str_field(&v, "channel")),
        duration: v.get("duration").and_then(Value::as_f64),
        thumbnail: str_field(&v, "thumbnail"),
        formats,
    })
}

fn parse_format(v: &Value) -> Option<FormatInfo> {
    let format_id = v.get("format_id").and_then(Value::as_str)?.to_string();
    let ext = str_field(v, "ext").unwrap_or_default();
    // Storyboard tracks ("mhtml") are hundreds of thumbnails packed as one entry — never a download pick.
    if ext == "mhtml" {
        return None;
    }
    Some(FormatInfo {
        format_id,
        ext,
        resolution: str_field(v, "resolution"),
        height: v.get("height").and_then(Value::as_u64),
        filesize: v
            .get("filesize")
            .and_then(Value::as_u64)
            .or_else(|| v.get("filesize_approx").and_then(Value::as_u64)),
        vcodec: str_field(v, "vcodec"),
        acodec: str_field(v, "acodec"),
        tbr: v.get("tbr").and_then(Value::as_f64),
        fps: v.get("fps").and_then(Value::as_f64),
        note: str_field(v, "format_note"),
    })
}

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub(crate) fn find_tool(name: &str) -> Option<std::path::PathBuf> {
    let path = env::var_os("PATH")?;
    env::split_paths(&path)
        .flat_map(|dir| candidates(name).into_iter().map(move |c| dir.join(c)))
        .find(|p| p.is_file())
}

fn candidates(name: &str) -> Vec<String> {
    #[cfg(windows)]
    {
        let mut out = vec![name.to_string()];
        let exts = env::var("PATHEXT").unwrap_or_else(|_| ".EXE;.CMD;.BAT;.COM".to_string());
        out.extend(
            exts.split(';')
                .filter(|e| !e.is_empty())
                .map(|e| format!("{name}{}", e.to_ascii_lowercase())),
        );
        out
    }
    #[cfg(not(windows))]
    {
        vec![name.to_string()]
    }
}

pub(crate) fn version_of(exe: &Path, args: &[&str]) -> Option<String> {
    let mut cmd = Command::new(exe);
    cmd.args(args);
    hide_window(&mut cmd);
    let out = cmd.output().ok()?;
    let text = if out.stdout.is_empty() {
        String::from_utf8_lossy(&out.stderr).into_owned()
    } else {
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    text.lines().next().map(str::trim).filter(|s| !s.is_empty()).map(str::to_string)
}

/// `ffmpeg version 7.1-full_build Copyright …` → `7.1-full_build`; `deno 2.1.4 (stable…)` → `2.1.4`.
fn clean_version(line: &str, prefix: &str) -> Option<String> {
    let rest = line.strip_prefix(prefix).unwrap_or(line).trim();
    rest.split_whitespace()
        .next()
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn tail(bytes: &[u8], lines: usize) -> String {
    let text = String::from_utf8_lossy(bytes);
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}

/// Same window, exposed as text: the plan's own failures are formatted from a `String` already.
pub(crate) fn tail_text(text: &str, lines: usize) -> String {
    let all: Vec<&str> = text.lines().collect();
    all[all.len().saturating_sub(lines)..].join("\n")
}

/// Hands a folder to the platform's file manager. Only the spawn is checked: `explorer` reports a
/// non-zero status even when it opened the window, so waiting on it would fail on success.
pub fn open_folder(dir: &Path) -> Result<(), String> {
    let mut cmd = if cfg!(windows) {
        let mut c = Command::new("explorer");
        c.arg(dir.as_os_str());
        c
    } else if cfg!(target_os = "macos") {
        let mut c = Command::new("open");
        c.arg(dir.as_os_str());
        c
    } else {
        let mut c = Command::new("xdg-open");
        c.arg(dir.as_os_str());
        c
    };
    hide_window(&mut cmd);
    cmd.spawn().map(|_| ()).map_err(|e| format!("E_OPEN_DIR|{e}"))
}

pub(crate) fn hide_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffmpeg_banner_is_trimmed_to_the_version() {
        let line = "ffmpeg version 7.1-full_build-www.gyan.dev Copyright (c) 2000-2024 the FFmpeg developers";
        assert_eq!(clean_version(line, "ffmpeg version ").as_deref(), Some("7.1-full_build-www.gyan.dev"));
    }

    #[test]
    fn deno_banner_is_trimmed_to_the_version() {
        assert_eq!(clean_version("deno 2.1.4 (stable, release, x86_64)", "deno ").as_deref(), Some("2.1.4"));
    }

    #[test]
    fn node_banner_keeps_the_v_prefix() {
        assert_eq!(clean_version("v22.11.0", "").as_deref(), Some("v22.11.0"));
    }

    #[test]
    fn tail_keeps_only_the_last_lines() {
        assert_eq!(tail(b"a\nb\nc\n", 2), "b\nc");
    }

    #[test]
    fn head_flattens_newlines_and_stops_at_the_char_budget() {
        assert_eq!(head("a\nbcdef", 4), "a bc");
        assert_eq!(head("短文", 10), "短文");
    }

    /// The reported case: four identical cookie complaints, one line worth showing.
    #[test]
    fn repeated_warnings_collapse_to_one() {
        let raw = b"WARNING: [youtube] The provided YouTube account cookies are no longer valid.\n\
WARNING: [youtube] The provided YouTube account cookies are no longer valid.\n\
[info] something harmless\n\
ERROR: [youtube] nope\n";
        assert_eq!(
            collect_warnings(raw),
            vec![
                "WARNING: [youtube] The provided YouTube account cookies are no longer valid.".to_string(),
                "ERROR: [youtube] nope".to_string()
            ]
        );
    }
}
