//! The run each settings row asks for.
//!
//! The preview itself needs yt-dlp and a cache directory, so it is not a unit-test target. What is
//! worth pinning is the wiring: an empty `-o` falls back to yt-dlp's default template, `-P` pairs
//! itself with a minimal `-o`, `-S` brings the `-f` it sorts, and the rows that have no computed
//! result ask for nothing at all. A mistake in any of these shows up as a blank row, not a crash.

use yt_dlp_gui_lib::preview::{job_for, Job};

#[test]
fn empty_output_template_falls_back_to_yt_dlps_default() {
    let job = job_for("-o", "   ").expect("-o always previews");
    assert_eq!(job.args, vec!["-o", "%(title)s [%(id)s].%(ext)s"]);
    assert_eq!(job.print, "filename");
}

#[test]
fn the_template_is_passed_through_untouched() {
    let job = job_for("-o", " %(uploader)s/%(title)s.%(ext)s ").expect("-o always previews");
    assert_eq!(job.args, vec!["-o", "%(uploader)s/%(title)s.%(ext)s"]);
}

#[test]
fn paths_get_a_minimal_template_so_the_answer_is_a_path() {
    let job = job_for("-P", "D:\\Downloads").expect("-P previews a path");
    assert_eq!(
        job.args,
        vec!["-P", "D:\\Downloads", "-o", "%(id)s.%(ext)s"]
    );
    assert_eq!(job.print, "filename");
}

#[test]
fn a_format_expression_asks_which_stream_won() {
    let job = job_for("-f", "bv*[height<=720]+ba").expect("-f previews the selection");
    assert_eq!(job.args, vec!["-f", "bv*[height<=720]+ba"]);
    assert!(job.print.contains("%(format_id)s"));
}

#[test]
fn the_derived_row_asks_the_same_question_as_minus_f() {
    assert_eq!(job_for("formatExpr", "bv*"), job_for("-f", "bv*"));
}

#[test]
fn sorting_brings_the_format_it_sorts() {
    let job = job_for("-S", "res:720").expect("-S previews the winner");
    assert_eq!(job.args, vec!["-S", "res:720", "-f", "bv*+ba/b"]);
    assert_eq!(job.print, "%(format_id)s|%(resolution)s|%(vcodec)s|%(acodec)s");
}

#[test]
fn subtitle_languages_are_read_back_as_data() {
    let job = job_for("--sub-langs", "zh-Hans,en").expect("--sub-langs previews the filter");
    assert!(job.args.contains(&"--write-subs".to_string()));
    assert_eq!(job.print, "%(requested_subtitles)j");
}

#[test]
fn an_empty_box_previews_nothing() {
    for option in ["-P", "-f", "formatExpr", "-S", "--sub-langs"] {
        assert_eq!(job_for(option, "  "), None, "{option} needs a value");
    }
}

#[test]
fn rows_without_a_computed_result_preview_nothing() {
    for option in ["--proxy", "-r", "-R", "--add-headers", "--download-archive", "-N"] {
        assert_eq!(job_for(option, "anything"), None, "{option} has no preview");
    }
}

/// `Job` is compared by callers that only care whether two spellings ask the same thing.
#[test]
fn jobs_compare_by_their_arguments() {
    let one = Job {
        args: vec!["-o".to_string(), "x".to_string()],
        print: "filename",
    };
    let two = job_for("-o", "x").expect("-o previews");
    assert_eq!(one, two);
}
