//! `-J` parsing pinned against a recorded dump, so shape changes in yt-dlp surface here instead of in the UI.

use yt_dlp_gui_lib::ytdlp::parse_probe_json;

const SAMPLE: &str = include_str!("fixtures/probe_sample.json");

#[test]
fn parses_header_fields() {
    let info = parse_probe_json(SAMPLE).expect("sample must parse");
    assert_eq!(info.title, "Sample Clip — Full HD");
    assert_eq!(info.uploader.as_deref(), Some("Sample Channel"));
    assert_eq!(info.duration, Some(212.0));
    assert!(info.thumbnail.unwrap().starts_with("https://"));
}

#[test]
fn drops_storyboard_tracks() {
    let info = parse_probe_json(SAMPLE).unwrap();
    assert_eq!(info.formats.len(), 4);
    assert!(info.formats.iter().all(|f| f.ext != "mhtml"));
}

#[test]
fn keeps_audio_only_and_video_only_entries() {
    let info = parse_probe_json(SAMPLE).unwrap();
    let audio = info.formats.iter().find(|f| f.format_id == "140").unwrap();
    assert_eq!(audio.vcodec.as_deref(), Some("none"));
    assert_eq!(audio.resolution.as_deref(), Some("audio only"));

    let video = info.formats.iter().find(|f| f.format_id == "137").unwrap();
    assert_eq!(video.acodec.as_deref(), Some("none"));
    assert_eq!(video.height, Some(1080));
}

#[test]
fn falls_back_to_approximate_size() {
    let info = parse_probe_json(SAMPLE).unwrap();
    let by_id = |id: &str| info.formats.iter().find(|f| f.format_id == id).unwrap();
    assert_eq!(by_id("22").filesize, Some(41_014_322));
    assert_eq!(by_id("137").filesize, Some(114_310_400));
    assert_eq!(by_id("140").filesize, Some(3_435_612));
}

#[test]
fn tolerates_missing_optional_fields() {
    let info = parse_probe_json(r#"{"title":"t","formats":[{"format_id":"x","ext":"mp4"}]}"#).unwrap();
    assert_eq!(info.uploader, None);
    assert_eq!(info.duration, None);
    assert_eq!(info.formats[0].height, None);
    assert_eq!(info.formats[0].filesize, None);
}

#[test]
fn tolerates_absent_formats_list() {
    let info = parse_probe_json(r#"{"title":"t"}"#).unwrap();
    assert!(info.formats.is_empty());
}

#[test]
fn rejects_malformed_json() {
    let err = parse_probe_json("not json").unwrap_err();
    assert!(err.starts_with("E_PROBE_FAILED|"));
}
