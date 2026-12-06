//! The download command line, pinned. The option panel owns `-P`, `-f` and `-x`; putting any of
//! them back here would silently override what the panel wrote to the config file.

use std::path::Path;
use yt_dlp_gui_lib::tasks::download_args;

const URL: &str = "https://example.com/watch?v=abc";

/// The bug this test exists for: these four were once appended after `--config-locations`, so every
/// download used the download page's pick instead of the panel's.
const PANEL_ONLY: [&str; 4] = ["-P", "-f", "-x", "--audio-format"];

#[test]
fn never_repeats_an_option_the_panel_owns() {
    let config = Path::new(r"C:\Data\yt-dlp.conf");
    let cookie = Path::new(r"C:\Data\youtube_cookies.txt");
    let args = download_args(Some(config), URL, Some(cookie));
    for forbidden in PANEL_ONLY {
        assert!(
            !args.iter().any(|arg| arg.as_str() == forbidden),
            "{forbidden} must come from the config file, not the command line: {args:?}"
        );
    }
}

#[test]
fn points_at_the_gui_config_and_ignores_every_other_one() {
    let config = Path::new(r"C:\Data\yt-dlp.conf");
    let args = download_args(Some(config), URL, None);
    assert_eq!(args.first().map(String::as_str), Some("--ignore-config"));
    let at = args
        .iter()
        .position(|arg| arg.as_str() == "--config-locations")
        .expect("a config with options must be passed through");
    assert_eq!(args[at + 1].as_str(), r"C:\Data\yt-dlp.conf");
}

#[test]
fn skips_the_config_argument_when_there_is_no_file() {
    let args = download_args(None, URL, None);
    assert!(!args.iter().any(|arg| arg.as_str() == "--config-locations"));
    assert!(args.iter().any(|arg| arg.as_str() == "--ignore-config"));
}

#[test]
fn keeps_the_progress_contract() {
    let args = download_args(None, URL, None);
    let at = args
        .iter()
        .position(|arg| arg.as_str() == "--progress-template")
        .expect("progress parsing depends on this template");
    assert_eq!(args[at + 1], "download:PROGRESS %(progress)j");
    assert!(args.iter().any(|arg| arg.as_str() == "--newline"));
}

#[test]
fn sends_cookies_only_when_there_is_a_file() {
    let cookie = Path::new(r"C:\Data\youtube_cookies.txt");
    let with = download_args(None, URL, Some(cookie));
    let at = with.iter().position(|arg| arg.as_str() == "--cookies").expect("cookie file was given");
    assert_eq!(with[at + 1].as_str(), r"C:\Data\youtube_cookies.txt");

    let without = download_args(None, URL, None);
    assert!(!without.iter().any(|arg| arg.as_str() == "--cookies"));
}

#[test]
fn ends_with_the_url() {
    let args = download_args(Some(Path::new(r"C:\Data\yt-dlp.conf")), URL, None);
    assert_eq!(args.last().map(String::as_str), Some(URL));
}
