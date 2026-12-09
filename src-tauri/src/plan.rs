//! What a download will actually turn into, answered by yt-dlp instead of re-derived here.
//!
//! The card on the download page must not describe a selection this crate guessed: `-f` expansion,
//! format sorting, merge compatibility and the output template are all yt-dlp's business, and a
//! second implementation would drift silently. `--load-info-json` plus `-O` runs that same code on
//! an already-fetched dump, so the answer costs no network and cannot disagree with the download.

use serde::Serialize;
use serde_json::Value;
use std::path::Path;
use std::process::Command;

use crate::ytdlp;

/// Settings that only decide whether a request can reach the site.
///
/// A metadata read is not a download: `-f`, `-x`, `-P` and friends shape what gets saved, and
/// letting them into the read is what made an unmatchable `-f` hide the title of a video that had
/// resolved fine. Proxy and friends are the exception — without them YouTube answers nothing.
pub const NETWORK_KEYS: [&str; 4] = ["--proxy", "--add-headers", "--force-ipv4", "--socket-timeout"];

/// The one list of flags the panel writes, taken whole so the aliases are not typed twice:
/// `--force-ipv4` is spelled `-4` in a hand-written conf, and a private copy here would stop
/// matching the day that alias changed.
const OPTIONS_JSON: &str = include_str!("../../src/shared/ytdlpOptions.json");

/// The `PLAN` line `-O` prints. `|` cannot appear in a filename on any platform we ship to.
const PLAN_TEMPLATE: &str =
    "PLAN|%(format_id)s|%(ext)s|%(resolution)s|%(vcodec)s|%(acodec)s|%(filename)s";

const PLAN_PREFIX: &str = "PLAN|";

/// One switch the download page can flip for a single URL. Nothing here is written to the config.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Overrides {
    /// `-f` from the read-mode control or from the warning strip's "临时改格式".
    pub format: Option<String>,
    /// Free-form arguments from the temporary box, already split.
    pub extra_args: Vec<String>,
    /// 2.4: neither consult nor update the archive file.
    pub ignore_archive: bool,
}

impl Overrides {
    /// The argv fragment this layer adds. `-f` comes first so a hand-written `-f` in the box wins:
    /// yt-dlp keeps the last occurrence.
    pub fn args(&self) -> Vec<String> {
        let mut args = Vec::new();
        if let Some(expr) = self.format.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            args.push("-f".to_string());
            args.push(expr.to_string());
        }
        args.extend(self.extra_args.iter().filter(|a| !a.trim().is_empty()).cloned());
        if self.ignore_archive {
            // Without `--no-break-on-existing` a config-level `--break-on-existing` would still stop
            // the queue dead — it is what turns "already recorded" into an aborted run.
            args.push("--no-download-archive".to_string());
            args.push("--no-break-on-existing".to_string());
        }
        args
    }

    /// The first `-f` the temporary box spells out, so the format actually used can be logged.
    pub fn explicit_format(&self) -> Option<String> {
        self.extra_args
            .iter()
            .position(|arg| arg == "-f")
            .and_then(|at| self.extra_args.get(at + 1))
            .cloned()
            .or_else(|| self.format.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stream {
    pub format_id: String,
    pub resolution: Option<String>,
    pub vcodec: Option<String>,
    pub acodec: Option<String>,
}

/// The card's contents. Empty is a valid answer (`-f` matched nothing): the media still shows.
#[derive(Debug, Default, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub video: Option<Stream>,
    pub audio: Option<Stream>,
    /// Final container, after `--merge-output-format` / `--remux-video`.
    pub ext: Option<String>,
    /// Absolute path the file will land on, from `%(filename)s`.
    pub path: Option<String>,
    /// Subtitle languages this config would write, present in this video.
    pub subs: Vec<String>,
    /// The subset of `subs` that only exists as auto-generated captions.
    pub auto_subs: Vec<String>,
    /// The `-f` the config asked for when yt-dlp refused it.
    pub rejected_format: Option<String>,
}

/// Lines of the GUI's conf that a metadata read may carry. Values are split the way the conf
/// quotes them, because the caller passes them as separate argv entries, not as a shell word.
pub fn network_args(conf: &str) -> Vec<String> {
    let keys = network_keys();
    let mut args = Vec::new();
    for line in conf.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let named = keys.iter().any(|key| line == *key || line.starts_with(&format!("{key} ")));
        if named {
            args.extend(split_line(line));
        }
    }
    args
}

/// The four keys above plus every spelling the manifest knows for them.
fn network_keys() -> Vec<String> {
    let mut keys: Vec<String> = NETWORK_KEYS.iter().map(|key| key.to_string()).collect();
    let parsed: Value = match serde_json::from_str(OPTIONS_JSON) {
        Ok(value) => value,
        // A manifest this build cannot read is not worth failing a fetch over.
        Err(_) => return keys,
    };
    let Some(entries) = parsed.get("managed").and_then(Value::as_array) else {
        return keys;
    };
    for entry in entries {
        let key = entry.get("key").and_then(Value::as_str).unwrap_or_default();
        if !NETWORK_KEYS.contains(&key) {
            continue;
        }
        // `legacy` is normally import-only, but a hand-edited conf can still spell a proxy that
        // way, and a connectivity line is worth honouring wherever it is written.
        for field in ["aliases", "legacy"] {
            if let Some(list) = entry.get(field).and_then(Value::as_array) {
                keys.extend(list.iter().filter_map(Value::as_str).map(str::to_string));
            }
        }
    }
    keys
}

/// Splits one conf line into argv entries. Only double quotes appear in what this crate writes,
/// so that is all the guessing this needs.
pub fn split_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for ch in line.chars() {
        match ch {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// Runs `-O` on a dump and reads back the plan. `dump` must be a `-J` output for the same URL.
pub fn compute(
    dump: &Path,
    conf: Option<&Path>,
    extra: &[String],
    rejected_format: Option<String>,
) -> Result<Plan, String> {
    let exe = ytdlp::find_tool("yt-dlp").ok_or_else(|| "E_NO_YTDLP".to_string())?;
    let mut cmd = Command::new(exe);
    cmd.args(["--ignore-config", "--encoding", "utf-8"]);
    if let Some(path) = conf {
        cmd.arg("--config-locations").arg(path);
    }
    cmd.arg("--load-info-json").arg(dump);
    cmd.arg("-O").arg(PLAN_TEMPLATE);
    cmd.args(extra);
    ytdlp::hide_window(&mut cmd);

    let out = cmd.output().map_err(|e| format!("E_SPAWN_FAILED|{e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let plan = stdout.lines().find_map(parse_plan_line);
    match plan {
        Some(mut plan) => {
            plan.rejected_format = rejected_format;
            Ok(plan)
        }
        // A refused `-f` is the one failure worth reporting instead of swallowing: the page shows
        // the media and says which expression lost, which is more than an empty card would.
        None => {
            let stderr = String::from_utf8_lossy(&out.stderr);
            if stderr.contains("Requested format is not available") {
                Ok(Plan { rejected_format, ..Plan::default() })
            } else {
                Err(format!("E_PLAN_FAILED|{}", ytdlp::tail_text(stderr.as_ref(), 20)))
            }
        }
    }
}

/// `PLAN|248+251|mkv|1920x1080|vp9|opus|C:\out\t [id].mkv`
///
/// `NA` is yt-dlp's word for a field the format does not carry; it means "absent", not "failed".
pub fn parse_plan_line(line: &str) -> Option<Plan> {
    let rest = line.strip_prefix(PLAN_PREFIX)?;
    let fields: Vec<&str> = rest.splitn(6, '|').collect();
    if fields.len() < 6 {
        return None;
    }
    let (format_id, ext, resolution, vcodec, acodec, path) = (
        fields[0].trim(),
        known(fields[1]),
        known(fields[2]),
        known(fields[3]),
        known(fields[4]),
        known(fields[5]),
    );
    let ids: Vec<&str> = format_id.split('+').filter(|id| !id.is_empty()).collect();
    if ids.is_empty() {
        return None;
    }

    let mut plan = Plan { ext, path, ..Plan::default() };
    if ids.len() >= 2 {
        // A merge: first id is the video stream, second the audio one.
        plan.video = Some(Stream {
            format_id: ids[0].to_string(),
            resolution,
            vcodec,
            acodec: None,
        });
        plan.audio = Some(Stream {
            format_id: ids[1].to_string(),
            resolution: None,
            vcodec: None,
            acodec,
        });
    } else {
        // One stream can be video-only, audio-only or both; the codecs say which.
        if vcodec.is_some() {
            plan.video = Some(Stream {
                format_id: ids[0].to_string(),
                resolution,
                vcodec,
                acodec: None,
            });
        }
        if acodec.is_some() {
            plan.audio = Some(Stream {
                format_id: ids[0].to_string(),
                resolution: None,
                vcodec: None,
                acodec,
            });
        }
    }
    Some(plan)
}

/// Which subtitles this config would write for this video.
///
/// yt-dlp decides that from `--write-subs` / `--write-auto-subs` plus `--sub-langs`, matched
/// against what the dump lists. Matching here rather than printing the configured value keeps the
/// card honest: `--sub-langs "zh.*,en"` on a video with no Chinese track writes English only.
pub fn subtitle_selection(conf: &str, dump: &Value) -> (Vec<String>, Vec<String>) {
    let mut write_subs = false;
    let mut write_auto = false;
    let mut patterns: Vec<String> = Vec::new();
    for line in conf.lines().map(str::trim) {
        // `--embed-subs` downloads the subtitle files before muxing them, so a config that only
        // embeds still asks for languages: reporting "none" there was a lie about the download.
        if line == "--write-subs" || line == "--embed-subs" {
            write_subs = true;
        } else if line == "--write-auto-subs" {
            write_auto = true;
        } else if let Some(rest) = line.strip_prefix("--sub-langs ") {
            patterns = split_line(rest)
                .first()
                .map(|value| {
                    value
                        .split(',')
                        .map(|lang| lang.trim().to_lowercase())
                        .filter(|lang| !lang.is_empty())
                        .collect()
                })
                .unwrap_or_default();
        }
    }
    if patterns.is_empty() {
        // yt-dlp's own default when `--sub-langs` is absent.
        patterns.push("all".to_string());
    }

    let subs = if write_subs {
        select(dump, "subtitles", &patterns)
    } else {
        Vec::new()
    };
    let mut auto = Vec::new();
    if write_auto {
        for lang in select(dump, "automatic_captions", &patterns) {
            if !subs.contains(&lang) {
                auto.push(lang);
            }
        }
    }
    (subs, auto)
}

fn select(dump: &Value, field: &str, patterns: &[String]) -> Vec<String> {
    let mut hits: Vec<String> = dump
        .get(field)
        .and_then(Value::as_object)
        .map(|map| {
            map.keys()
                .filter(|lang| patterns.iter().any(|pattern| lang_matches(pattern, lang)))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    hits.sort();
    hits
}

/// `--sub-langs` entries are either a plain language code, `all`, or a prefix ending in `.*`.
pub fn lang_matches(pattern: &str, lang: &str) -> bool {
    let lang = lang.to_lowercase();
    if pattern == "all" {
        return true;
    }
    if let Some(prefix) = pattern.strip_suffix(".*") {
        return lang == prefix || lang.starts_with(&format!("{prefix}-"));
    }
    lang == pattern || lang.starts_with(&format!("{pattern}-"))
}

fn known(raw: &str) -> Option<String> {
    let value = raw.trim();
    if value.is_empty() || value == "NA" || value == "None" || value == "none" {
        return None;
    }
    Some(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The manifest is the single source for spellings: `-4` has to be recognised as `--force-ipv4`
    /// without either file listing it by hand.
    #[test]
    fn the_manifest_aliases_come_along() {
        let keys = network_keys();
        assert!(keys.contains(&"-4".to_string()));
        let conf = "-4\n--proxy http://127.0.0.1:7890\n";
        assert_eq!(
            network_args(conf),
            vec!["-4".to_string(), "--proxy".to_string(), "http://127.0.0.1:7890".to_string()]
        );
    }

    #[test]
    fn only_network_lines_survive_the_filter() {
        let conf = "# header\n-f bv*+ba/b\n--proxy http://127.0.0.1:7890\n-P D:\\out\n--sub-langs \"zh.*,en\"\n--force-ipv4\n";
        assert_eq!(
            network_args(conf),
            vec!["--proxy".to_string(), "http://127.0.0.1:7890".to_string(), "--force-ipv4".to_string()]
        );
    }

    #[test]
    fn quoted_values_come_out_as_one_argv_entry() {
        assert_eq!(
            split_line("--add-headers \"User-Agent: Mozilla/5.0 (Windows)\""),
            vec!["--add-headers".to_string(), "User-Agent: Mozilla/5.0 (Windows)".to_string()]
        );
    }

    #[test]
    fn a_merged_pick_splits_into_two_streams() {
        let plan = parse_plan_line("PLAN|248+251|mkv|1920x1080|vp9|opus|C:\\out\\t [id].mkv").unwrap();
        assert_eq!(plan.video.as_ref().unwrap().format_id, "248");
        assert_eq!(plan.video.as_ref().unwrap().vcodec.as_deref(), Some("vp9"));
        assert_eq!(plan.audio.as_ref().unwrap().format_id, "251");
        assert_eq!(plan.audio.as_ref().unwrap().acodec.as_deref(), Some("opus"));
        assert_eq!(plan.ext.as_deref(), Some("mkv"));
        assert_eq!(plan.path.as_deref(), Some("C:\\out\\t [id].mkv"));
    }

    #[test]
    fn a_single_stream_reports_the_track_it_carries() {
        let plan = parse_plan_line("PLAN|mp4|mp4|NA|NA|NA|/tmp/out/mov_bbb.mp4").unwrap();
        assert!(plan.video.is_none());
        assert!(plan.audio.is_none());
        assert_eq!(plan.ext.as_deref(), Some("mp4"));
    }

    #[test]
    fn an_audio_only_pick_has_no_video_stream() {
        let plan = parse_plan_line("PLAN|251|webm|NA|NA|opus|/out/x.webm").unwrap();
        assert!(plan.video.is_none());
        assert_eq!(plan.audio.as_ref().unwrap().acodec.as_deref(), Some("opus"));
    }

    #[test]
    fn subtitle_patterns_follow_yt_dlp_spelling() {
        assert!(lang_matches("zh.*", "zh-Hans"));
        assert!(lang_matches("zh.*", "zh"));
        assert!(lang_matches("en", "en-US"));
        assert!(!lang_matches("zh.*", "en"));
        assert!(lang_matches("all", "anything"));
    }

    #[test]
    fn only_languages_the_video_has_are_listed() {
        let dump: Value = serde_json::json!({
            "subtitles": {"en": [{"ext": "vtt"}], "de": [{"ext": "vtt"}]},
            "automatic_captions": {"zh-Hans": [{"ext": "vtt"}], "en": [{"ext": "vtt"}]}
        });
        let conf = "--write-subs\n--write-auto-subs\n--sub-langs \"zh.*,en\"\n";
        let (subs, auto) = subtitle_selection(conf, &dump);
        assert_eq!(subs, vec!["en".to_string()]);
        assert_eq!(auto, vec!["zh-Hans".to_string()]);
    }

    /// `--embed-subs` alone still downloads the subtitle files; the card must not claim otherwise.
    #[test]
    fn embedding_counts_as_wanting_subtitles() {
        let dump: Value = serde_json::json!({"subtitles": {"en": [{"ext": "vtt"}]}});
        let (subs, _auto) = subtitle_selection("--embed-subs\n--sub-langs \"en\"\n", &dump);
        assert_eq!(subs, vec!["en".to_string()]);
    }

    #[test]
    fn no_subtitle_switches_mean_no_subtitle_rows() {
        let dump: Value = serde_json::json!({"subtitles": {"en": []}});
        let (subs, auto) = subtitle_selection("-f bv\n", &dump);
        assert!(subs.is_empty() && auto.is_empty());
    }

    #[test]
    fn archive_switch_adds_both_flags() {
        let overrides = Overrides { ignore_archive: true, ..Overrides::default() };
        assert_eq!(
            overrides.args(),
            vec!["--no-download-archive".to_string(), "--no-break-on-existing".to_string()]
        );
    }

    #[test]
    fn a_hand_written_format_beats_the_read_mode_one() {
        let overrides = Overrides {
            format: Some("bv*[height<=720]+ba".to_string()),
            extra_args: vec!["-f".to_string(), "22".to_string()],
            ignore_archive: false,
        };
        // `-f` from the box is appended last, so yt-dlp keeps it.
        assert_eq!(
            overrides.args(),
            vec![
                "-f".to_string(),
                "bv*[height<=720]+ba".to_string(),
                "-f".to_string(),
                "22".to_string()
            ]
        );
        assert_eq!(overrides.explicit_format().as_deref(), Some("22"));
    }
}
