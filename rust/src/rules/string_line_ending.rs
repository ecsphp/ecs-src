use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Ends the lines in strings and in HTML with "\\n".
pub struct StringLineEnding;

impl Fixer for StringLineEnding {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\StringNotation\StringLineEndingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}StringNotation/StringLineEndingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            let start = match t.kind {
                // the line break right after "?>" belongs to the tag
                Kind::InlineHtml if i > 0 && s.kind(i - 1) == Kind::CloseTag => {
                    line_break(&t.value, true).unwrap_or(0)
                }
                Kind::InlineHtml => 0,
                // and the first one of a heredoc to its label
                Kind::String if t.starts_heredoc() => line_end(&t.value),
                Kind::String => 0,
                _ => continue,
            };
            let fixed = with_line_feeds(&t.value, start);
            if fixed != t.value {
                s.set_value(i, fixed);
                changed = true;
            }
        }
        changed
    }
}

/// The length of the line break at the start of v, like \R in a regular expression.
fn line_break(v: &[u8], is_utf8: bool) -> Option<usize> {
    match v {
        [b'\r', b'\n', ..] => Some(2),
        [b'\r' | b'\n' | 0x0b | 0x0c, ..] => Some(1),
        [0xc2, 0x85, ..] if is_utf8 => Some(2),
        [0xe2, 0x80, 0xa8 | 0xa9, ..] if is_utf8 => Some(3),
        [0x85, ..] if !is_utf8 => Some(1),
        _ => None,
    }
}

fn line_end(v: &[u8]) -> usize {
    let start = v.iter().position(|c| matches!(c, b'\r' | b'\n'));
    start.map_or(v.len(), |start| {
        start + line_break(&v[start..], true).unwrap_or(0)
    })
}

fn with_line_feeds(v: &[u8], start: usize) -> Vec<u8> {
    let is_utf8 = std::str::from_utf8(v).is_ok();
    let mut fixed = v[..start].to_vec();
    let mut i = start;
    while i < v.len() {
        if let Some(len) = line_break(&v[i..], is_utf8) {
            fixed.push(b'\n');
            i += len;
        } else {
            fixed.push(v[i]);
            i += 1;
        }
    }
    fixed
}
