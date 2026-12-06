//! Cookies live beside yt-dlp — `<yt-dlp dir>/Cookies/<host>_cookies.txt` — and are normalised to
//! Netscape format on disk, because that is the only shape `--cookies` accepts. Imports may arrive
//! as extension JSON, a header string or a Netscape dump; all three collapse to the same 7 columns.

use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::ytdlp;

const DIR_NAME: &str = "Cookies";
const SUFFIX: &str = "_cookies.txt";
const HEADER: &str = "# Netscape HTTP Cookie File";

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CookieFile {
    pub domain: String,
    pub path: String,
    pub count: usize,
    pub bytes: u64,
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub domain: String,
    pub path: String,
    pub count: usize,
    /// What the pasted text was recognised as: `netscape` | `json` | `header`.
    pub format: String,
}

struct Row {
    domain: String,
    subdomains: bool,
    path: String,
    secure: bool,
    expires: i64,
    name: String,
    value: String,
    http_only: bool,
}

// ---------------------------------------------------------------- location

/// Cookies live in `Data/Cookies`, beside the config the GUI owns.
///
/// They answer to the GUI rather than to yt-dlp: a `PATH` that points at a different yt-dlp must
/// not take the user's logins with it, and the panel has to open even when yt-dlp is not installed
/// at all — which the old `<yt-dlp dir>/Cookies` location made impossible.
pub fn cookie_dir() -> Result<PathBuf, String> {
    let data = crate::config::data_dir()
        .ok_or_else(|| "E_COOKIE_DIR|config directory unavailable".to_string())?;
    let dir = data.join(DIR_NAME);
    fs::create_dir_all(&dir).map_err(|e| format!("E_COOKIE_DIR|{e}"))?;
    Ok(dir)
}

/// What a one-time move out of an older version's folder did, for the log.
#[derive(Debug, PartialEq)]
pub struct Migration {
    pub from: PathBuf,
    pub moved: usize,
    pub skipped: usize,
}

/// Moves cookies an older version left at `<yt-dlp dir>/Cookies` into `Data/Cookies`, once.
///
/// Each file is copied, read back, compared, and only then removed from the old place: losing a
/// cookie file means losing a login, so nothing is deleted on trust. No `.bak` either — the GUI
/// does not scatter copies through the user's folders. A file that already exists at the
/// destination is left alone and counted as skipped.
pub fn migrate_legacy() -> Option<Migration> {
    let exe = ytdlp::find_tool("yt-dlp")?;
    // Through a shim/symlink the "install dir" is the target's, not the shim's — same rule the
    // old location used, so this looks exactly where the old version wrote.
    let exe = fs::canonicalize(&exe).unwrap_or(exe);
    let legacy = exe.parent()?.join(DIR_NAME);
    let target = cookie_dir().ok()?;
    if !legacy.is_dir() || legacy == target {
        return None;
    }

    let mut moved = 0;
    let mut skipped = 0;
    for entry in fs::read_dir(&legacy).ok()?.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            skipped += 1;
            continue;
        };
        if !name.ends_with(SUFFIX) {
            skipped += 1;
            continue;
        }
        let destination = target.join(name);
        if destination.exists() {
            skipped += 1;
            continue;
        }
        let Ok(bytes) = fs::read(entry.path()) else {
            skipped += 1;
            continue;
        };
        if fs::write(&destination, &bytes).is_err() {
            skipped += 1;
            continue;
        }
        if fs::read(&destination).ok().as_deref() != Some(bytes.as_slice()) {
            let _ = fs::remove_file(&destination);
            skipped += 1;
            continue;
        }
        if fs::remove_file(entry.path()).is_err() {
            // The copy is good either way; leaving the original is the safe end of this.
            skipped += 1;
            continue;
        }
        moved += 1;
    }

    // Only when it is empty now: anything else in there was not ours to remove.
    if fs::read_dir(&legacy)
        .map(|mut entries| entries.next().is_none())
        .unwrap_or(false)
    {
        let _ = fs::remove_dir(&legacy);
    }

    Some(Migration {
        from: legacy,
        moved,
        skipped,
    })
}

pub fn path_for(dir: &Path, domain: &str) -> PathBuf {
    dir.join(format!("{domain}{SUFFIX}"))
}

// ---------------------------------------------------------------- domain helpers

/// Accepts `https://www.youtube.com/watch?v=x`, `www.youtube.com:443` or `.youtube.com` — the file
/// name is the bare host, so the UI can hand over whatever the user pasted.
pub fn sanitize_domain(input: &str) -> Result<String, String> {
    let mut s = input.trim().to_ascii_lowercase();
    if let Some(at) = s.find("://") {
        s = s[at + 3..].to_string();
    }
    if let Some(at) = s.find('/') {
        s.truncate(at);
    }
    if let Some(at) = s.find(':') {
        s.truncate(at);
    }
    let s = s.trim_start_matches('.').to_string();
    let valid = !s.is_empty()
        && s.contains('.')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    if !valid {
        return Err("E_COOKIE_DOMAIN|invalid domain".to_string());
    }
    Ok(s)
}

pub fn url_host(url: &str) -> Option<String> {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit_once('@').map(|(_, h)| h).unwrap_or(authority);
    let host = host.split(':').next().unwrap_or(host);
    let host = host.trim_start_matches('.').to_ascii_lowercase();
    (!host.is_empty()).then_some(host)
}

/// Exact host first, then its parents: a `youtube.com` file also serves `music.youtube.com`.
pub fn cookie_file_for(url: &str, enabled: bool) -> Option<PathBuf> {
    if !enabled {
        return None;
    }
    let dir = cookie_dir().ok()?;
    let host = url_host(url)?;
    let mut candidate = host.as_str();
    loop {
        let path = path_for(&dir, candidate);
        if has_rows(&path) {
            return Some(path);
        }
        match candidate.split_once('.') {
            Some((_, parent)) if parent.contains('.') => candidate = parent,
            _ => return None,
        }
    }
}

fn has_rows(path: &Path) -> bool {
    fs::read_to_string(path).map(|t| !rows_from_netscape(&t).is_empty()).unwrap_or(false)
}

// ---------------------------------------------------------------- conversion

fn parse(raw: &str, domain: &str) -> Result<(Vec<Row>, &'static str), String> {
    let text = raw.trim();
    if text.is_empty() {
        return Err("E_COOKIE_EMPTY|nothing to import".to_string());
    }
    let parsed = if text.starts_with('[') || text.starts_with('{') {
        (rows_from_json(text, domain)?, "json")
    } else if looks_like_netscape(text) {
        (rows_from_netscape(text), "netscape")
    } else {
        (rows_from_header(text, domain), "header")
    };
    if parsed.0.is_empty() {
        return Err("E_COOKIE_EMPTY|no cookies recognised".to_string());
    }
    Ok(parsed)
}

/// Returns `(netscape_text, format, count)`.
pub fn convert(raw: &str, domain: &str) -> Result<(String, &'static str, usize), String> {
    let (rows, format) = parse(raw, domain)?;
    Ok((compose(&rows), format, rows.len()))
}

fn compose(rows: &[Row]) -> String {
    let mut out = String::from(HEADER);
    out.push('\n');
    for r in rows {
        let prefix = if r.http_only { "#HttpOnly_" } else { "" };
        out.push_str(&format!(
            "{prefix}{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            r.domain,
            if r.subdomains { "TRUE" } else { "FALSE" },
            r.path,
            if r.secure { "TRUE" } else { "FALSE" },
            r.expires,
            r.name,
            r.value
        ));
    }
    out
}

fn looks_like_netscape(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.strip_prefix("#HttpOnly_").unwrap_or(line);
        !line.starts_with('#') && line.split('\t').count() >= 7
    })
}

fn rows_from_netscape(text: &str) -> Vec<Row> {
    text.lines()
        .filter_map(|line| {
            let (line, http_only) = match line.strip_prefix("#HttpOnly_") {
                Some(rest) => (rest, true),
                None => (line, false),
            };
            if line.trim().is_empty() || line.starts_with('#') {
                return None;
            }
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 7 {
                return None;
            }
            Some(Row {
                domain: f[0].to_string(),
                subdomains: f[1].eq_ignore_ascii_case("TRUE"),
                path: f[2].to_string(),
                secure: f[3].eq_ignore_ascii_case("TRUE"),
                expires: f[4].parse().unwrap_or(0),
                name: f[5].to_string(),
                value: f[6].to_string(),
                http_only,
            })
        })
        .collect()
}

/// `SID=abc; HSID=def`, optionally prefixed with `Cookie:`. Header strings carry no domain, expiry or
/// flags, so the pasted domain fills the gap and the entries start as session cookies.
fn rows_from_header(text: &str, domain: &str) -> Vec<Row> {
    let body = match text.get(..7) {
        Some(head) if head.eq_ignore_ascii_case("cookie:") => &text[7..],
        _ => text,
    };
    body.split(';')
        .filter_map(|part| {
            let (name, value) = part.split_once('=')?;
            let name = name.trim();
            if name.is_empty() {
                return None;
            }
            Some(Row {
                domain: format!(".{domain}"),
                subdomains: true,
                path: "/".to_string(),
                secure: true,
                expires: 0,
                name: name.to_string(),
                value: value.trim().to_string(),
                http_only: false,
            })
        })
        .collect()
}

fn rows_from_json(text: &str, domain: &str) -> Result<Vec<Row>, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("E_COOKIE_JSON|{e}"))?;
    let list = v
        .get("cookies")
        .and_then(Value::as_array)
        .or_else(|| v.as_array())
        .ok_or_else(|| "E_COOKIE_JSON|expected an array of cookies".to_string())?;

    Ok(list
        .iter()
        .filter_map(|c| {
            let name = text_of(c.get("name"))?;
            let value = text_of(c.get("value"))?;
            let host = text_of(c.get("domain"))
                .map(|d| d.trim().trim_start_matches('.').to_string())
                .filter(|d| !d.is_empty())
                .unwrap_or_else(|| domain.to_string());
            // Extension exports use `expirationDate`; some forks use `expires`/`expiration`.
            let expires = c
                .get("expirationDate")
                .or_else(|| c.get("expires"))
                .or_else(|| c.get("expiration"))
                .and_then(Value::as_f64)
                .map(|f| f as i64)
                .unwrap_or(0);
            Some(Row {
                domain: format!(".{host}"),
                subdomains: true,
                path: text_of(c.get("path")).unwrap_or_else(|| "/".to_string()),
                secure: truthy(c.get("secure")),
                expires,
                name,
                value,
                http_only: truthy(c.get("httpOnly")),
            })
        })
        .collect())
}

fn text_of(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

// ---------------------------------------------------------------- commands

#[tauri::command]
pub fn cookies_dir() -> Result<String, String> {
    Ok(cookie_dir()?.display().to_string())
}

#[tauri::command]
pub fn cookies_list() -> Result<Vec<CookieFile>, String> {
    let dir = cookie_dir()?;
    let entries = match fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return Ok(Vec::new()),
    };
    let mut out: Vec<CookieFile> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            let domain = name.strip_suffix(SUFFIX)?.to_string();
            let path = entry.path();
            let count = fs::read_to_string(&path)
                .map(|t| rows_from_netscape(&t).len())
                .unwrap_or(0);
            Some(CookieFile {
                domain,
                path: path.display().to_string(),
                count,
                bytes: entry.metadata().map(|m| m.len()).unwrap_or(0),
            })
        })
        .collect();
    out.sort_by(|a, b| a.domain.cmp(&b.domain));
    Ok(out)
}

/// Raw file text, so "edit" round-trips through the same import path (a Netscape dump re-imports to
/// itself).
#[tauri::command]
pub fn cookies_read(domain: String) -> Result<String, String> {
    let domain = sanitize_domain(&domain)?;
    let path = path_for(&cookie_dir()?, &domain);
    fs::read_to_string(&path).map_err(|e| format!("E_COOKIE_READ|{e}"))
}

#[tauri::command]
pub fn cookies_import(domain: String, raw: String) -> Result<ImportResult, String> {
    let domain = sanitize_domain(&domain)?;
    let (text, format, count) = convert(&raw, &domain)?;
    let path = path_for(&cookie_dir()?, &domain);
    fs::write(&path, text).map_err(|e| format!("E_COOKIE_WRITE|{e}"))?;
    Ok(ImportResult {
        domain,
        path: path.display().to_string(),
        count,
        format: format.to_string(),
    })
}

#[tauri::command]
pub fn cookies_delete(domain: String) -> Result<(), String> {
    let domain = sanitize_domain(&domain)?;
    let path = path_for(&cookie_dir()?, &domain);
    fs::remove_file(&path).map_err(|e| format!("E_COOKIE_DELETE|{e}"))
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InspectResult {
    pub format: String,
    pub count: usize,
    /// Most frequent first. Empty for header strings, which carry no domain at all.
    pub domains: Vec<String>,
}

#[tauri::command]
pub fn cookies_inspect(raw: String) -> Result<InspectResult, String> {
    let (rows, format) = parse(&raw, "")?;
    let mut counts: Vec<(String, usize)> = Vec::new();
    for row in &rows {
        let domain = row.domain.trim_start_matches('.').to_string();
        if domain.is_empty() {
            continue;
        }
        match counts.iter_mut().find(|(name, _)| *name == domain) {
            Some((_, seen)) => *seen += 1,
            None => counts.push((domain, 1)),
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Ok(InspectResult {
        format: format.to_string(),
        count: rows.len(),
        domains: counts.into_iter().map(|(domain, _)| domain).collect(),
    })
}

#[tauri::command]
pub fn open_cookies_dir() -> Result<(), String> {
    let dir = cookie_dir()?;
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
    ytdlp::hide_window(&mut cmd);
    cmd.spawn().map(|_| ()).map_err(|e| format!("E_COOKIE_DIR|{e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_string_becomes_netscape_rows() {
        let (text, format, count) = convert("Cookie: SID=abc; HSID=def", "youtube.com").unwrap();
        assert_eq!((format, count), ("header", 2));
        assert!(text.starts_with(HEADER));
        assert!(text.contains(".youtube.com\tTRUE\t/\tTRUE\t0\tSID\tabc"));
        // Re-importing what we wrote must be lossless.
        assert_eq!(convert(&text, "youtube.com").unwrap().2, 2);
    }

    #[test]
    fn json_export_keeps_flags_and_expiry() {
        let raw = r#"[{"domain":".youtube.com","name":"SID","value":"abc","path":"/","secure":true,
            "httpOnly":true,"expirationDate":1790000000}]"#;
        let (text, format, count) = convert(raw, "youtube.com").unwrap();
        assert_eq!((format, count), ("json", 1));
        assert!(text.contains("#HttpOnly_.youtube.com\tTRUE\t/\tTRUE\t1790000000\tSID\tabc"));
    }

    #[test]
    fn domain_accepts_urls_and_bare_hosts() {
        assert_eq!(sanitize_domain("https://www.YouTube.com/watch?v=x").unwrap(), "www.youtube.com");
        assert_eq!(sanitize_domain("bilibili.com:443").unwrap(), "bilibili.com");
        assert_eq!(sanitize_domain(" .example.com ").unwrap(), "example.com");
        assert!(sanitize_domain("localhost").is_err());
        assert!(sanitize_domain("../../etc/passwd").is_err());
    }

    #[test]
    fn host_is_extracted_from_odd_urls() {
        assert_eq!(url_host("https://user@music.youtube.com:443/watch?v=1").as_deref(), Some("music.youtube.com"));
        assert_eq!(url_host("https://example.com").as_deref(), Some("example.com"));
        assert_eq!(url_host(""), None);
    }

    #[test]
    fn junk_is_rejected_instead_of_written_blank() {
        assert!(convert("   ", "example.com").is_err());
        assert!(convert("[{\"name\":\"x\"}]", "example.com").is_err());
    }
}
