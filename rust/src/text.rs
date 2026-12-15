//! Unicode-aware trimming of byte text. Text that is not valid UTF-8 is handled
//! as ASCII, its other bytes counting as non-space.

fn chars(v: &[u8]) -> Vec<(usize, char)> {
    match std::str::from_utf8(v) {
        Ok(text) => text.char_indices().collect(),
        Err(_) => v
            .iter()
            .map(|&c| {
                if c.is_ascii() {
                    c as char
                } else {
                    char::REPLACEMENT_CHARACTER
                }
            })
            .enumerate()
            .collect(),
    }
}

fn trim(v: &[u8], skip: fn(char) -> bool) -> &[u8] {
    let chars = chars(v);
    let Some(first) = chars.iter().position(|&(_, c)| !skip(c)) else {
        return &[];
    };
    let last = chars.iter().rposition(|&(_, c)| !skip(c)).unwrap_or(first);
    let end = chars.get(last + 1).map_or(v.len(), |&(at, _)| at);
    &v[chars[first].0..end]
}

fn is_space_or_star(c: char) -> bool {
    c == '*' || c.is_whitespace()
}

/// What "\s" matches in PCRE.
pub fn is_space(c: u8) -> bool {
    matches!(c, b'\t' | b'\n' | b'\x0c' | b'\r' | b' ')
}

/// Length of the space v starts with, what "\s" matches in PCRE's UTF-8 mode.
pub fn leading_space_len(v: &[u8]) -> usize {
    let mut len = 0;
    while let Some(&c) = v.get(len) {
        let size = if c.is_ascii() {
            1
        } else {
            let char_at = |n: usize| std::str::from_utf8(v.get(len..len + n)?).ok();
            let space = (2..=3).find_map(char_at);
            space
                .filter(|text| text.trim_start().is_empty())
                .map_or(0, str::len)
        };
        if size == 0 || (c.is_ascii() && !is_space(c) && c != 0x0b) {
            break;
        }
        len += size;
    }
    len
}

pub fn trim_space(v: &[u8]) -> &[u8] {
    trim(v, char::is_whitespace)
}

pub fn trim_space_and_stars(v: &[u8]) -> &[u8] {
    trim(v, is_space_or_star)
}

/// v holds text, then a line break (PCRE's \\R), then more text.
pub fn spans_lines(v: &[u8]) -> bool {
    let is_break = |c: char| {
        matches!(
            c,
            '\n' | '\u{b}' | '\u{c}' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}'
        )
    };
    chars(trim_space_and_stars(v))
        .iter()
        .any(|&(_, c)| is_break(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_unicode_space() {
        assert_eq!(trim_space("\u{a0} a b \u{2003}".as_bytes()), b"a b");
        assert_eq!(trim_space(b" \xe9 "), b"\xe9");
        assert_eq!(trim_space(b" \t"), b"");
        assert_eq!(
            trim_space_and_stars("* \u{e9} *".as_bytes()),
            "\u{e9}".as_bytes()
        );
    }

    #[test]
    fn finds_text_on_several_lines() {
        assert!(spans_lines(b" a\n * b"));
        assert!(!spans_lines(b"\n * a\n "));
    }
}
