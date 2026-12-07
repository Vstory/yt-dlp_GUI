//! The Rust half of the validation contract.
//!
//! `src/shared/validateSamples.json` is also read by `src/lib/validate.samples.test.ts`: one file of
//! cases, two implementations, so a rule that only one side knows about goes red immediately.

use serde::Deserialize;
use serde_json::{json, Map};
use yt_dlp_gui_lib::config::{serialize, validate};

#[derive(Deserialize)]
struct Sample {
    check: Option<String>,
    value: String,
    windows: Option<String>,
    posix: Option<String>,
}

#[test]
fn the_panel_rules_and_the_file_rules_agree() {
    let rows: Vec<Sample> = serde_json::from_str(include_str!("../../src/shared/validateSamples.json"))
        .expect("the shared sample file parses");
    assert!(rows.len() >= 50, "the sample file lost cases");

    for row in rows {
        let check = row.check.as_deref();
        assert_eq!(
            validate::judge(check, &row.value, true).map(str::to_string),
            row.windows,
            "windows: {:?} against {:?}",
            row.value,
            check
        );
        assert_eq!(
            validate::judge(check, &row.value, false).map(str::to_string),
            row.posix,
            "posix: {:?} against {:?}",
            row.value,
            check
        );
    }
}

/// The keys are the manifest's own (`-N`, not `--concurrent-fragments`); the message names the long
/// spelling because that is what the conf carries.
#[test]
fn a_dirty_value_is_refused_rather_than_written() {
    let mut options = Map::new();
    options.insert("-N".into(), json!("0"));
    let err = serialize::render(&options).unwrap_err();
    assert!(err.starts_with("E_OPTION_INVALID:--concurrent-fragments:int"), "{err}");

    let mut options = Map::new();
    options.insert("--audio-quality".into(), json!("loud"));
    let err = serialize::render(&options).unwrap_err();
    assert!(err.starts_with("E_OPTION_INVALID:--audio-quality:quality"), "{err}");
}

/// The six values the table was rewritten for: legal to yt-dlp, and never to be refused here.
#[test]
fn a_legal_but_unusual_value_still_gets_written() {
    for (key, value) in [
        ("-N", "32"),
        ("--audio-quality", "128K"),
        ("--sub-langs", "en.*,ja"),
        ("--remux-video", "aac>m4a/mkv"),
        ("--sponsorblock-mark", "all,-filler"),
        ("--sponsorblock-remove", "sponsor,selfpromo"),
    ] {
        let mut options = Map::new();
        options.insert(key.into(), json!(value));
        let text = serialize::render(&options)
            .unwrap_or_else(|err| panic!("{key}={value} was refused: {err}"));
        assert!(text.contains(value), "{key} is missing from:\n{text}");
    }
}
