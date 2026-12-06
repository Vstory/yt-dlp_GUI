//! `StreamNotes` turns yt-dlp's own output into the two lines that make a run self-describing:
//! which format ran, and whether it was the one asked for.

use yt_dlp_gui_lib::tasks::StreamNotes;

fn feed(lines: &[&str]) -> StreamNotes {
    let mut notes = StreamNotes::default();
    for line in lines {
        notes.observe(line);
    }
    notes
}

#[test]
fn the_chosen_format_is_taken_from_the_line_that_names_it() {
    let notes = feed(&[
        "[youtube] Extracting URL: https://example.com/watch?v=abc",
        "[info] abc: Downloading 1 format(s): 137+140",
    ]);

    assert_eq!(notes.format.as_deref(), Some("137+140"));
    assert!(!notes.fell_back);
    assert_eq!(notes.summary().as_deref(), Some("format=137+140"));
}

#[test]
fn a_fallback_is_remembered_and_said_out_loud() {
    let notes = feed(&[
        "[info] Requested format is not available, falling back to 18",
        "[info] abc: Downloading 1 format(s): 18",
    ]);

    assert!(notes.fell_back);
    assert_eq!(
        notes.summary().as_deref(),
        Some("format=18 (fell back from the requested one)")
    );
}

#[test]
fn a_run_that_never_named_a_format_claims_none() {
    let notes = feed(&["ERROR: Unsupported URL: https://example.com"]);

    assert_eq!(notes.format, None);
    assert_eq!(notes.summary(), None);
}

#[test]
fn sponsorblock_sections_are_counted() {
    let notes = feed(&[
        "[SponsorBlock] Removing segment 0.0-12.5",
        "[SponsorBlock] Removing segment 30.0-45.2",
        "[download] 100% of 42.11MiB",
    ]);

    assert_eq!(notes.segments, 2);
}

#[test]
fn a_sponsorblock_line_that_is_not_a_removal_does_not_count() {
    let notes = feed(&[
        "[SponsorBlock] Fetching SponsorBlock segments",
        "[SponsorBlock] Found 2 segments in this video",
    ]);

    assert_eq!(notes.segments, 0);
}
