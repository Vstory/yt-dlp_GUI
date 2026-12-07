//! Reads the config files yt-dlp would load and turns the managed subset into GUI options.
//!
//! Read-only by construction: nothing here opens a file for writing, so an import can never damage
//! the user's own configs. Decoding still goes through `encoding::inspect`, because a GBK file has
//! to be read correctly before it can be understood — but the bytes on disk stay untouched.

use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::encoding::inspect;
use super::serialize::{resolve, Kind};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    pub label: String,
    pub path: String,
    pub encoding: String,
    /// Managed options this file contributed. Zero still means it was read and had nothing for us.
    pub taken: usize,
}

#[derive(Debug, Serialize)]
pub struct Ignored {
    pub file: String,
    pub line: usize,
    pub text: String,
    /// `Some("cookies")` when the GUI already owns that switch on its own command line.
    pub note: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct Preview {
    pub options: Map<String, Value>,
    pub ignored: Vec<Ignored>,
    pub sources: Vec<Source>,
}

/// Later files win, which is the order yt-dlp itself applies them in.
pub fn preview() -> Result<Preview, String> {
    let exe = crate::ytdlp::find_tool("yt-dlp");
    let mut options = Map::new();
    let mut ignored = Vec::new();
    let mut sources = Vec::new();

    for (label, path) in discover(exe.as_deref()) {
        let Ok(bytes) = fs::read(&path) else { continue };
        let (text, encoding) = inspect(&bytes);
        let mut taken = 0;
        collect(&text, &path, &mut options, &mut ignored, &mut taken);
        sources.push(Source {
            label,
            path: path.display().to_string(),
            encoding: encoding.to_string(),
            taken,
        });
    }

    if sources.is_empty() {
        return Err("E_IMPORT_FAILED".to_string());
    }
    Ok(Preview { options, ignored, sources })
}

/// Reads one config file into the managed option map, reusing the import parser.
///
/// Used for the GUI's own conf at startup, when the panel has nothing stored: a reinstall keeps the
/// file (the uninstaller leaves a non-empty install folder alone) but can lose the WebView profile
/// that held the copy.
pub fn load(path: &Path) -> Result<Map<String, Value>, String> {
    let bytes = fs::read(path).map_err(|err| format!("E_CONFIG_UNREADABLE|{err}"))?;
    let (text, _) = inspect(&bytes);
    let mut options = Map::new();
    let mut ignored = Vec::new();
    let mut taken = 0;
    collect(&text, path, &mut options, &mut ignored, &mut taken);
    Ok(options)
}

/// The files yt-dlp reports it loaded, or the documented lookup order when the probe tells us
/// nothing. The probe is the only source that knows about a `--config-locations` inside a config.
fn discover(exe: Option<&Path>) -> Vec<(String, PathBuf)> {
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut out = Vec::new();

    if let Some(exe) = exe {
        for (label, path) in super::reported(exe) {
            let path = PathBuf::from(path);
            if seen.insert(path.clone()) {
                out.push((label, path));
            }
        }
    }
    if !out.is_empty() {
        return out;
    }

    for (label, path) in super::candidates() {
        if !path.is_file() || !seen.insert(path.clone()) {
            continue;
        }
        // A file carrying this stops every lower tier from loading at all.
        let stops = fs::read(&path)
            .ok()
            .map(|bytes| {
                inspect(&bytes).0.lines().any(|line| {
                    let line = line.trim();
                    line == "--ignore-config" || line.starts_with("--ignore-config ")
                })
            })
            .unwrap_or(false);
        out.push((label.to_string(), path));
        if stops {
            break;
        }
    }
    out
}

/// Line by line, because that is how yt-dlp reads them: one option per line is the documented
/// shape, and a value never spans a line break.
fn collect(
    text: &str,
    path: &Path,
    options: &mut Map<String, Value>,
    ignored: &mut Vec<Ignored>,
    taken: &mut usize,
) {
    let file = path.display().to_string();

    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // Quoting is POSIX: `-o "%(title)s [%(id)s].%(ext)s"` is one value, and an unbalanced quote
        // is a broken line rather than a reason to give up on the file.
        let Some(tokens) = shlex::split(line) else {
            ignored.push(Ignored { file: file.clone(), line: index + 1, text: line.to_string(), note: None });
            continue;
        };

        let mut at = 0;
        while at < tokens.len() {
            let token = &tokens[at];
            if !token.starts_with('-') {
                at += 1;
                continue;
            }
            match resolve(token) {
                Some(hit) => match hit.kind {
                    Kind::Flag => {
                        options.insert(hit.key.to_string(), Value::Bool(!hit.off));
                        *taken += 1;
                        at += 1;
                    }
                    Kind::Value => {
                        if let Some(value) = tokens.get(at + 1) {
                            // A header row stores only its value, so the header name has to come
                            // off. A `--add-headers` line for some other header is not ours and
                            // stays out of the panel — it would otherwise land in the User-Agent box.
                            let stored = match hit.wrap {
                                None => Some(value.clone()),
                                Some(prefix) => strip_header(value, prefix).map(str::to_string),
                            };
                            match stored {
                                Some(stored) => {
                                    options.insert(hit.key.to_string(), Value::String(stored));
                                    *taken += 1;
                                }
                                None => ignored.push(Ignored {
                                    file: file.clone(),
                                    line: index + 1,
                                    text: format!("{token} {value}"),
                                    note: None,
                                }),
                            }
                            at += 2;
                        } else {
                            at += 1;
                        }
                    }
                },
                None => {
                    // Swallow the value too, or `--exec foo` reports as two separate losses.
                    let mut span = token.clone();
                    let mut width = 1;
                    if let Some(value) = tokens.get(at + 1) {
                        if !value.starts_with('-') {
                            span.push(' ');
                            span.push_str(value);
                            width = 2;
                        }
                    }
                    ignored.push(Ignored {
                        file: file.clone(),
                        line: index + 1,
                        text: span,
                        note: cookies_note(token),
                    });
                    at += width;
                }
            }
        }
    }
}

/// `User-Agent: Mozilla/5.0` against the row's `User-Agent: ` prefix. The name is compared without
/// case and the space after the colon is optional: that half is typed by hand.
fn strip_header<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    let colon = prefix.find(':')?;
    let name = &prefix[..colon];
    let rest = value.get(name.len()..)?;
    if !rest.starts_with(':') || !value.get(..name.len())?.eq_ignore_ascii_case(name) {
        return None;
    }
    Some(rest[1..].trim_start())
}

fn cookies_note(token: &str) -> Option<&'static str> {
    matches!(token, "--cookies" | "--cookies-from-browser").then_some("cookies")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> (Map<String, Value>, Vec<Ignored>) {
        let mut options = Map::new();
        let mut ignored = Vec::new();
        let mut taken = 0;
        collect(text, Path::new("C:\\config.txt"), &mut options, &mut ignored, &mut taken);
        (options, ignored)
    }

    #[test]
    fn managed_options_are_taken_and_aliases_normalise() {
        let (options, ignored) = parse("-f bv*+ba\n--format ba\n-x\n");
        // The later line wins, as it would for yt-dlp.
        assert_eq!(options["-f"], Value::String("ba".into()));
        assert_eq!(options["-x"], Value::Bool(true));
        assert!(ignored.is_empty());
    }

    #[test]
    fn a_quoted_value_stays_one_token() {
        let (options, _) = parse("-o \"%(title)s [%(id)s].%(ext)s\"\n");
        assert_eq!(options["-o"], Value::String("%(title)s [%(id)s].%(ext)s".into()));
    }

    #[test]
    fn comments_and_blank_lines_are_skipped() {
        let (options, ignored) = parse("# coding: utf-8\n\n   \n# -f ba\n--proxy 127.0.0.1:1080\n");
        assert_eq!(options.len(), 1);
        assert_eq!(options["--proxy"], Value::String("127.0.0.1:1080".into()));
        assert!(ignored.is_empty());
    }

    #[test]
    fn an_unknown_option_is_reported_with_its_value() {
        let (options, ignored) = parse("--exec \"rm -rf /tmp\"\n");
        assert!(options.is_empty());
        assert_eq!(ignored.len(), 1);
        assert_eq!(ignored[0].text, "--exec rm -rf /tmp");
        assert_eq!(ignored[0].line, 1);
    }

    #[test]
    fn the_negated_spelling_becomes_false() {
        let (options, _) = parse("--no-write-subs\n");
        assert_eq!(options["--write-subs"], Value::Bool(false));
    }

    #[test]
    fn cookies_are_flagged_rather_than_hidden() {
        let (_, ignored) = parse("--cookies C:/a.txt\n");
        assert_eq!(ignored[0].note, Some("cookies"));
        assert_eq!(ignored[0].text, "--cookies C:/a.txt");
    }

    #[test]
    fn a_header_line_keeps_only_its_value() {
        let (options, ignored) = parse("--add-headers \"User-Agent: Mozilla/5.0 (X11)\"\n");
        assert_eq!(options["--add-headers"], Value::String("Mozilla/5.0 (X11)".into()));
        assert!(ignored.is_empty());
    }

    #[test]
    fn the_header_name_is_matched_without_case_or_the_optional_space() {
        let (options, _) = parse("--add-headers \"user-agent:Mozilla/5.0\"\n");
        assert_eq!(options["--add-headers"], Value::String("Mozilla/5.0".into()));
    }

    /// The GUI owns the file, so a header it cannot represent is reported and dropped rather than
    /// landing in the User-Agent box or being silently rewritten as a User-Agent.
    #[test]
    fn another_header_is_reported_and_left_out() {
        let (options, ignored) = parse("--add-headers \"Referer: https://example.com\"\n");
        assert!(options.is_empty());
        assert_eq!(ignored.len(), 1);
        assert_eq!(ignored[0].text, "--add-headers Referer: https://example.com");
    }

    /// alpha.16 wrote `--user-agent`, and the value there is bare.
    #[test]
    fn the_old_user_agent_line_still_loads() {
        let (options, _) = parse("--user-agent Mozilla/5.0\n");
        assert_eq!(options["--add-headers"], Value::String("Mozilla/5.0".into()));
    }

    #[test]
    fn a_broken_quote_costs_one_line() {
        let (options, ignored) = parse("-o \"unterminated\n--no-mtime\n");
        assert_eq!(options["--no-mtime"], Value::Bool(true));
        assert_eq!(ignored.len(), 1);
        assert_eq!(ignored[0].line, 1);
    }

    #[test]
    fn a_value_option_without_a_value_is_skipped() {
        let (options, ignored) = parse("-f\n");
        assert!(options.is_empty());
        assert!(ignored.is_empty());
    }

    #[test]
    fn the_guis_own_conf_loads_into_the_option_map() {
        let dir = std::env::temp_dir().join(format!("ytdlp-gui-load-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("yt-dlp.conf");
        fs::write(&path, b"# coding: utf-8\n-f bv*[height<=720]+ba/b\n--no-mtime\n").unwrap();

        let options = load(&path).unwrap();
        assert_eq!(options["-f"], Value::String("bv*[height<=720]+ba/b".into()));
        assert_eq!(options["--no-mtime"], Value::Bool(true));

        let _ = fs::remove_dir_all(&dir);
    }
}
