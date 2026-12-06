//! What yt-dlp will make of a config file's bytes, mirroring its `determine_file_encoding`: a BOM
//! wins, then a `# coding:` line, then the system locale.
//!
//! The GUI no longer writes these files, so nothing here touches the disk. Decoding is needed only
//! when importing, where reading a GBK config with the wrong codec would turn every option value
//! into mojibake before it ever reached the panel.

use encoding_rs::Encoding;

/// The text and the codec it was read with. The label is what the import preview shows, so a user
/// whose values look odd can see why.
pub(super) fn inspect(bytes: &[u8]) -> (String, &'static str) {
    // A BOM beats every declaration and yt-dlp skips those bytes, so the file already behaves.
    if let Some((encoding, bom_len)) = Encoding::for_bom(bytes) {
        let (text, ..) = encoding.decode(&bytes[bom_len..]);
        return (text.into_owned(), encoding.name());
    }
    if let Some(encoding) = declared_encoding(bytes) {
        let (text, ..) = encoding.decode(bytes);
        // A file declaring UTF-8 is reported as UTF-8 even though the label it used may be a variant.
        return (text.into_owned(), if encoding == encoding_rs::UTF_8 { "UTF-8" } else { encoding.name() });
    }
    match std::str::from_utf8(bytes) {
        // Option lines are ASCII, and ASCII reads the same under every legacy codec.
        Ok(text) if bytes.is_ascii() => (text.to_owned(), "ASCII"),
        Ok(text) => (text.to_owned(), "UTF-8"),
        // The last resort label is a guess: GB18030 decodes a zh-CN Windows file correctly, but a
        // Big5 or Shift_JIS file also "decodes" under it — as noise, with no error to notice.
        Err(_) => {
            let (text, ..) = encoding_rs::GB18030.decode(bytes);
            (text.into_owned(), "GBK")
        }
    }
}

/// The declared codec name, mirrored from yt-dlp's PREAMBLES:
/// `^#(?:\s+-\*-)?\s*coding\s*:\s*(\S+)(?:\s+-\*-)?\s*$` applied with `re.match`, so only the first
/// line can match, `#` must be column 0, and `-*-` wrapping is optional.
fn declared_name(line: &str) -> Option<&str> {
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
        // The `-*-` form is a declaration to yt-dlp too.
        assert_eq!(declared_encoding(b"# -*- coding: cp932 -*-\n"), Some(encoding_rs::SHIFT_JIS));
        assert_eq!(declared_encoding(b"# -*- coding: utf-8 -*-\n"), Some(encoding_rs::UTF_8));
    }

    #[test]
    fn bom_beats_declaration() {
        let (text, encoding) = inspect(b"\xEF\xBB\xBF# coding: gbk\n--no-mtime\n");
        assert_eq!(encoding, "UTF-8");
        assert!(text.starts_with("# coding: gbk"));
    }

    #[test]
    fn declaration_beats_the_locale_guess() {
        let raw = gbk("# 中文注释\n--no-mtime\n");
        assert_eq!(inspect(&raw).1, "GBK");

        // Undeclared GBK bytes are read as a guess; a declaration saying UTF-8 has to win over that
        // guess, and these bytes really are UTF-8.
        let mut declared = b"# coding: utf-8\n".to_vec();
        declared.extend_from_slice("# 中文注释\n--no-mtime\n".as_bytes());
        let (text, encoding) = inspect(&declared);
        assert_eq!(encoding, "UTF-8");
        assert!(text.contains("中文注释"));
    }

    /// ASCII decodes identically under every legacy codec, so the label says what it is.
    #[test]
    fn ascii_is_reported_as_ascii() {
        let (_, encoding) = inspect(b"--no-mtime\n-f bv*+ba\n");
        assert_eq!(encoding, "ASCII");
    }

    #[test]
    fn a_declared_non_utf8_file_uses_its_codec() {
        let mut raw = b"# coding: gbk\n".to_vec();
        raw.extend_from_slice(&gbk("# 中文\n--no-mtime\n"));
        let (text, encoding) = inspect(&raw);
        assert_eq!(encoding, "GBK");
        assert!(text.contains("中文"));
    }

    /// The case yt-dlp#840 is about: undeclared UTF-8 is decoded as UTF-8 here, and only a zh-CN
    /// Windows reading the same file as cp936 would break.
    #[test]
    fn undeclared_utf8_is_read_as_utf8() {
        let (text, encoding) = inspect("# 中文注释\n--no-mtime\n".as_bytes());
        assert_eq!(encoding, "UTF-8");
        assert!(text.contains("中文注释"));
    }
}
