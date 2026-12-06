//! PATH probing and `-J` metadata parsing. No user-facing strings live here: callers map `E_*` codes.

use serde::Serialize;
use serde_json::Value;
use std::env;
use std::path::Path;
use std::process::Command;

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
    /// True when the first attempt failed and the clean-environment retry produced this result.
    pub ignored_config: bool,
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

#[tauri::command]
pub async fn probe(url: String) -> Result<MediaInfo, String> {
    tauri::async_runtime::spawn_blocking(move || probe_url(&url))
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

/// `yt-dlp -J --no-warnings --no-playlist <url>`; metadata comes from JSON only, never from `--list-formats`.
///
/// A user config that prints to stdout (e.g. `--print`) merges its lines into the JSON dump, which
/// parses as garbage while still exiting 0. So a failed attempt is retried once with
/// `--ignore-config`: downloads keep honouring the user's proxy/cookies, probing degrades instead.
pub fn probe_url(url: &str) -> Result<MediaInfo, String> {
    let exe = find_tool("yt-dlp").ok_or_else(|| "E_NO_YTDLP".to_string())?;
    match run_probe(&exe, url, false) {
        Ok(info) => Ok(info),
        Err(first) => run_probe(&exe, url, true)
            .map(|mut info| {
                info.ignored_config = true;
                info
            })
            // Both failed: the clean-environment error is the real cause, the first one explains the retry.
            .map_err(|second| format!("{second}\n(retried with --ignore-config: {first})")),
    }
}

fn run_probe(exe: &Path, url: &str, ignore_config: bool) -> Result<MediaInfo, String> {
    let mut cmd = Command::new(exe);
    cmd.args(["-J", "--no-warnings", "--no-playlist"]);
    if ignore_config {
        cmd.arg("--ignore-config");
    }
    cmd.arg(url);
    hide_window(&mut cmd);
    let out = cmd.output().map_err(|e| format!("E_SPAWN_FAILED|{e}"))?;
    if !out.status.success() {
        return Err(format!("E_PROBE_FAILED|{}", exit_detail(&out)));
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    // The head of stdout is what tells the two failure shapes apart: yt-dlp's own message, or a
    // JSON prefix polluted by config-driven printing.
    parse_probe_json(&stdout).map_err(|e| format!("{e}|stdout started with: {}", head(&stdout, 300)))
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
        ignored_config: false,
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

fn version_of(exe: &Path, args: &[&str]) -> Option<String> {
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
}
