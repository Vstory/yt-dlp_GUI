//! What yt-dlp will make of a config file's bytes, mirroring its `determine_file_encoding`: a BOM
//! wins, then a `# coding:` line, then the system locale.
//!
//! The GUI no longer writes these files — it only decodes them when importing — so nothing here
//! touches the disk. `Fix` describes what *would* have to change for yt-dlp to read the file
//! correctly, which is what the import preview reports.

use encoding_rs::Encoding;

/// Why a file has to be rewritten before yt-dlp reads it the way we do.
pub(super) enum Fix {
    /// Valid UTF-8 that nothing declares — a zh-CN Windows decodes it as cp936 and dies on the first
    /// non-ASCII byte (yt-dlp#840). Only a first line has to be added.
    Declaration,
    /// Not UTF-8 at all, so the whole file is rewritten from the guessed codec's text.
    Transcode,
}

/// The last resort label is a guess: GB18030 decodes a zh-CN Windows file correctly, but a Big5 or
/// Shift_JIS file also "decodes" under it — as noise, with no error to notice, and nothing reliable
/// separates those at config-file size.
pub(super) fn inspect(bytes: &[u8]) -> (String, &'static str, Option<Fix>) {
    // A BOM beats every declaration and yt-dlp skips those bytes, so the file already behaves.
    if let Some((encoding, bom_len)) = Encoding::for_bom(bytes) {
        let (text, ..) = encoding.decode(&bytes[bom_len..]);
        return (text.into_owned(), encoding.name(), None);
    }
    if let Some(encoding) = declared_encoding(bytes) {
        let (text, ..) = encoding.decode(bytes);
        if encoding == encoding_rs::UTF_8 {
            return (text.into_owned(), "UTF-8", None);
        }
        return (text.into_owned(), encoding.name(), Some(Fix::Transcode));
    }
    match std::str::from_utf8(bytes) {
        // Option lines are ASCII, and ASCII reads the same under every legacy codec.
        Ok(text) if bytes.is_ascii() => (text.to_owned(), "ASCII", None),
        Ok(text) => (text.to_owned(), "UTF-8", Some(Fix::Declaration)),
        Err(_) => {
            let (text, ..) = encoding_rs::GB18030.decode(bytes);
            (text.into_owned(), "GBK", Some(Fix::Transcode))
        }
    }
}

/// The declared codec name, mirrored from yt-dlp's PREAMBLES:
/// `^#(?:\s+-\*-)?\s*coding\s*:\s*(\S+)(?:\s+-\*-)?\s*$` applied with `re.match`, so only the first
/// line can match, `#` must be column 0, and `-*-` wrapping is optional.
pub(super) fn declared_name(line: &str) -> Option<&str> {
    let rest = line.strip_prefix('#')?.trim_start();
    let rest = rest.strip_prefix("-*-").map_or(rest, str::trim_start);
    let (key, value) = rest.split_once(':')?;
    // `# Coding: utf-8` is not a declaration to yt-dlp, so it must not be one to us either.
    if key.trim_end() != "coding" {
        return None;
    }
    let name = value.trim();
    let name = name.strip_suffix("-*-").map_or(name, str::trim_end);
    // yt-dlp's `(\S+)\s*$` allows no trailing word: `# coding: utf-8 extra` is not a declaration.
    if name.is_empty() || name.split_whitespace().count() > 1 {
        return None;
    }
    Some(name)
}

fn declared_encoding(bytes: &[u8]) -> Option<&'static Encoding> {
    // yt-dlp drops NULs before matching, so a UTF-16 file without a BOM still finds its declaration.
    let head: Vec<u8> = bytes.iter().copied().filter(|&byte| byte != 0).collect();
    let end = head.iter().position(|&byte| byte == b'\n').unwrap_or(head.len());
    let line = std::str::from_utf8(&head[..end]).ok()?;
    let name = declared_name(line)?;
    Encoding::for_label(name.as_bytes()).or_else(|| python_only_label(name))
}

/// Labels Python's `codecs` accepts that the Encoding Standard dropped. yt-dlp looks a config's
/// declaration up in Python, so a file saying `cp950` decodes as Big5 there but as GB18030 noise
/// here — the difference only shows up on import, where getting it wrong means mojibake.
fn python_only_label(name: &str) -> Option<&'static Encoding> {
    match name.to_ascii_lowercase().as_str() {
        "cp932" => Some(encoding_rs::SHIFT_JIS),
        "cp936" => Some(encoding_rs::GBK),
        "cp949" => Some(encoding_rs::EUC_KR),
        "cp950" => Some(encoding_rs::BIG5),
        _ => None,
    }
}

/// A declared codec is a first line, and only the first line; a `# coding:` further down is a plain
/// comment to yt-dlp.
pub(super) fn is_coding_line(line: &str) -> bool {
    declared_name(line).is_some()
}

/// Drops the declaration we may replace, so a joined/moved body never carries a second one.
pub(super) fn strip_coding_line(text: &str) -> &str {
    let text = text.trim_start_matches('\u{feff}');
    match text.split_once('\n') {
        Some((first, rest)) if is_coding_line(first) => rest,
        _ => text,
    }
}

/// The declaration is what keeps a non-ASCII config portable across locales. No BOM on top of it:
/// yt-dlp's docs require nothing before the declaration "even spaces or BOM", and a BOM would
/// outrank the very line we just wrote.
pub(super) fn with_coding_utf8(text: &str) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    format!("# coding: utf-8{eol}{}", strip_coding_line(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gbk(text: &str) -> Vec<u8> {
        encoding_rs::GB18030.encode(text).0.into_owned()
    }

    /// Each case is what yt-dlp's `re.match(rb'(?m)^#\s*coding\s*:\s*(\S+)\s*$', data)` accepts.
    #[test]
    fn declaration_is_read_like_yt_dlp() {
        assert_eq!(declared_encoding(b"# coding: utf-8\n--no-mtime"), Some(encoding_rs::UTF_8));
        assert_eq!(declared_encoding(b"#coding:utf-8\n"), Some(encoding_rs::UTF_8));
        assert_eq!(declared_encoding(b"#  coding  :  utf-8  \n"), Some(encoding_rs::UTF_8));
        assert_eq!(declared_encoding(b"#coding : gbk\r\n"), Some(encoding_rs::GBK));
        assert_eq!(declared_encoding(b"# coding: cp950\n"), Some(encoding_rs::BIG5));
        // Python-only spellings: WHATWG lists `ms932`/`gbk`/`big5` but not these.
        assert_eq!(declared_encoding(b"# coding: cp932\n"), Some(encoding_rs::SHIFT_JIS));
        assert_eq!(declared_encoding(b"# coding: cp936\n"), Some(encoding_rs::GBK));
        assert_eq!(declared_encoding(b"# coding: cp949\n"), Some(encoding_rs::EUC_KR));
        // `(\S+)` takes no trailing word, so this is not a declaration.
        assert_eq!(declared_encoding(b"# coding: utf-8 extra\n"), None);
        // Case-sensitive, and `#` must be the first byte on the first line.
        assert_eq!(declared_encoding(b"# Coding: utf-8\n"), None);
        assert_eq!(declared_encoding(b" # coding: utf-8\n"), None);
        assert_eq!(declared_encoding(b"--no-mtime\n# coding: utf-8\n"), None);
        // A label no decoder knows is not a declaration we can honour.
        assert_eq!(declared_encoding(b"# coding: no-such-codec\n"), None);
        // The `-*-` form is a declaration to yt-dlp too, so a real one must not be left behind when
        // the first line is replaced.
        assert_eq!(declared_encoding(b"# -*- coding: cp932 -*-\n"), Some(encoding_rs::SHIFT_JIS));
        assert_eq!(declared_encoding(b"# -*- coding: utf-8 -*-\n"), Some(encoding_rs::UTF_8));
    }

    #[test]
    fn bom_beats_declaration() {
        let (text, encoding, fix) = inspect(b"\xEF\xBB\xBF# coding: gbk\n--no-mtime\n");
        assert_eq!(encoding, "UTF-8");
        assert!(fix.is_none());
        assert!(text.starts_with("# coding: gbk"));
    }

    #[test]
    fn declaration_beats_the_locale_guess() {
        let raw = gbk("# 中文注释\n--no-mtime\n");
        assert_eq!(inspect(&raw).1, "GBK");
        assert!(matches!(inspect(&raw).2, Some(Fix::Transcode)));

        // Undeclared GBK bytes are read as a guess; a declaration saying UTF-8 has to win over that
        // guess, and these bytes really are UTF-8.
        let mut declared = b"# coding: utf-8\n".to_vec();
        declared.extend_from_slice("# 中文注释\n--no-mtime\n".as_bytes());
        let (text, encoding, fix) = inspect(&declared);
        assert_eq!(encoding, "UTF-8");
        assert!(fix.is_none());
        assert!(text.contains("中文注释"));
    }

    /// The case yt-dlp#840 is about: the bytes are already UTF-8, so nothing looks wrong, yet a
    /// zh-CN Windows decodes this file as cp936 and raises UnicodeDecodeError.
    #[test]
    fn undeclared_utf8_gets_a_declaration() {
        let (text, encoding, fix) = inspect("# 中文注释\n--no-mtime\n".as_bytes());
        assert_eq!(encoding, "UTF-8");
        assert!(matches!(fix, Some(Fix::Declaration)));
        assert_eq!(
            with_coding_utf8(&text),
            "# coding: utf-8\n# 中文注释\n--no-mtime\n",
        );
    }

    /// ASCII decodes identically under every legacy codec, so the file needs no first line at all.
    #[test]
    fn ascii_is_left_alone() {
        let (_, encoding, fix) = inspect(b"--no-mtime\n-f bv*+ba\n");
        assert_eq!(encoding, "ASCII");
        assert!(fix.is_none());
    }

    #[test]
    fn declared_non_utf8_is_transcoded() {
        let mut raw = b"# coding: gbk\n".to_vec();
        raw.extend_from_slice(&gbk("# 中文\n--no-mtime\n"));
        let (text, encoding, fix) = inspect(&raw);
        assert_eq!(encoding, "GBK");
        assert!(matches!(fix, Some(Fix::Transcode)));
        assert!(text.contains("中文"));
    }

    #[test]
    fn conversion_declares_utf8_once() {
        assert_eq!(with_coding_utf8("--no-mtime\n"), "# coding: utf-8\n--no-mtime\n");
        assert_eq!(with_coding_utf8("# coding: gbk\n-x\n"), "# coding: utf-8\n-x\n");
        assert_eq!(
            with_coding_utf8("-x\r\n-mm\r\n"),
            "# coding: utf-8\r\n-x\r\n-mm\r\n",
        );
        // A leftover BOM must not end up in front of the declaration, which yt-dlp forbids.
        assert_eq!(with_coding_utf8("\u{feff}-x\n"), "# coding: utf-8\n-x\n");
        // The `-*-` form is replaced, not stacked under a new first line.
        assert_eq!(with_coding_utf8("# -*- coding: gbk -*-\n-x\n"), "# coding: utf-8\n-x\n");
    }
}
