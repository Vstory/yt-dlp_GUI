//! The argv a settings row hands to the preview run.
//!
//! The preview itself needs yt-dlp and a cache directory, so it is not a unit-test target; what is
//! worth pinning is that an empty `-o` falls back to yt-dlp's default template and that `-P` pairs
//! itself with a minimal `-o`, since either mistake shows up as an empty preview rather than a crash.

use yt_dlp_gui_lib::preview::args_for;

#[test]
fn empty_output_template_falls_back_to_yt_dlps_default() {
    assert_eq!(
        args_for("-o", "   "),
        Some(vec![
            "-o".to_string(),
            "%(title)s [%(id)s].%(ext)s".to_string()
        ])
    );
}

#[test]
fn the_template_is_passed_through_untouched() {
    assert_eq!(
        args_for("-o", " %(uploader)s/%(title)s.%(ext)s "),
        Some(vec![
            "-o".to_string(),
            "%(uploader)s/%(title)s.%(ext)s".to_string()
        ])
    );
}

#[test]
fn paths_get_a_minimal_template_so_the_answer_is_a_path() {
    assert_eq!(
        args_for("-P", "D:\\Downloads"),
        Some(vec![
            "-P".to_string(),
            "D:\\Downloads".to_string(),
            "-o".to_string(),
            "%(id)s.%(ext)s".to_string()
        ])
    );
}

#[test]
fn an_empty_path_previews_nothing() {
    assert_eq!(args_for("-P", ""), None);
}

#[test]
fn rows_without_a_rendered_result_preview_nothing() {
    for option in ["-f", "-S", "--sub-langs", "--proxy"] {
        assert_eq!(args_for(option, "anything"), None, "{option} has no preview");
    }
}
