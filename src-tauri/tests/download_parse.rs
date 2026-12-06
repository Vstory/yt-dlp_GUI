//! Progress and final-path parsing pinned against recorded yt-dlp output lines.

use yt_dlp_gui_lib::tasks::{parse_final_path, parse_progress_line};

const FULL: &str = r#"PROGRESS {"status": "downloading", "downloaded_bytes": 1048576, "total_bytes": 10485760, "total_bytes_estimate": null, "fragment_index": null, "fragment_count": null, "elapsed": 1.2, "eta": 9.5, "speed": 873813.3, "filename": "/out/Clip [abc].f137.mp4", "tmpfilename": "/out/Clip [abc].f137.mp4.part", "percent": 10.0, "_percent_str": " 10.0%", "_speed_str": "853.33KiB/s", "_eta_str": "00:09"}"#;
const OLD_FORMAT: &str = r#"PROGRESS {"status": "downloading", "downloaded_bytes": 512000, "total_bytes": 10485760, "speed": null, "eta": null, "_percent_str": "  4.9%"}"#;

#[test]
fn parses_the_full_progress_payload() {
    let p = parse_progress_line(FULL).expect("line must parse");
    assert_eq!(p.percent, Some(10.0));
    assert_eq!(p.speed_bps, Some(873813.3));
    assert_eq!(p.eta_sec, Some(9.5));
    assert_eq!(p.downloaded_bytes, Some(1_048_576));
    assert_eq!(p.total_bytes, Some(10_485_760));
    assert_eq!(p.filename.as_deref(), Some("/out/Clip [abc].f137.mp4"));
}

#[test]
fn falls_back_to_the_formatted_percent() {
    let p = parse_progress_line(OLD_FORMAT).expect("line must parse");
    let percent = p.percent.expect("percent must be recovered");
    assert!((percent - 4.9).abs() < 1e-9, "got {percent}");
    assert_eq!(p.speed_bps, None);
    assert_eq!(p.eta_sec, None);
}

#[test]
fn falls_back_to_the_estimated_total() {
    let line = r#"PROGRESS {"downloaded_bytes": 10, "total_bytes": null, "total_bytes_estimate": 2048}"#;
    let p = parse_progress_line(line).unwrap();
    assert_eq!(p.total_bytes, Some(2048));
}

#[test]
fn ignores_lines_without_the_prefix() {
    assert!(parse_progress_line("[download]  42.3% of 10.00MiB at 1.00MiB/s").is_none());
}

#[test]
fn ignores_malformed_json() {
    assert!(parse_progress_line("PROGRESS {not json").is_none());
}

#[test]
fn finds_the_merged_file() {
    let line = r#"[Merger] Merging formats into "/out/Clip [abc].mp4""#;
    assert_eq!(parse_final_path(line).as_deref(), Some("/out/Clip [abc].mp4"));
}

#[test]
fn finds_the_extracted_audio_file() {
    let line = "[ExtractAudio] Destination: /out/Clip [abc].mp3";
    assert_eq!(parse_final_path(line).as_deref(), Some("/out/Clip [abc].mp3"));
}

#[test]
fn ignores_unrelated_log_lines() {
    assert!(parse_final_path("[youtube] Extracting URL: https://example.com/x").is_none());
}
