use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::trim_space;
use crate::token::Kind;

/// Removes a comment with no content ("//", "#", "/* */").
pub struct NoEmptyComment;

impl Fixer for NoEmptyComment {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Comment\NoEmptyCommentFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Comment/NoEmptyCommentFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 1;
        while i < s.len() {
            if s.kind(i) != Kind::Comment {
                i += 1;
                continue;
            }
            let (end, empty) = comment_block(s, i);
            if empty {
                (i..=end).for_each(|j| s.clear_and_merge_space(j));
                changed = true;
            }
            i = end + 1;
        }
        if changed {
            s.clear_empty_tokens();
        }
        changed
    }
}

#[derive(PartialEq)]
enum Style {
    Hash,
    DoubleSlash,
    SlashAsterisk,
}

fn style(v: &[u8]) -> Style {
    if v.starts_with(b"#") {
        Style::Hash
    } else if v.starts_with(b"/*") {
        Style::SlashAsterisk
    } else {
        Style::DoubleSlash
    }
}

fn has_no_content(v: &[u8]) -> bool {
    let body = match style(v) {
        Style::Hash => &v[1..],
        Style::DoubleSlash => &v[2..],
        Style::SlashAsterisk => {
            let body = v[2..].strip_suffix(b"*/").unwrap_or(&v[2..]);
            return body.iter().all(|c| *c == b'*' || c.is_ascii_whitespace());
        }
    };
    trim_space(body).is_empty()
}

/// The last token of the block of same-style line comments that starts at i,
/// and whether every comment in it is empty.
fn comment_block(s: &Stream, i: usize) -> (usize, bool) {
    let first = style(&s.at(i).value);
    let mut empty = has_no_content(&s.at(i).value);
    if first == Style::SlashAsterisk {
        return (i, empty);
    }
    let mut j = i + 1;
    while j < s.len() {
        let t = s.at(j);
        if t.kind == Kind::Comment {
            if style(&t.value) != first {
                break;
            }
            empty = empty && has_no_content(&t.value);
        } else if t.kind != Kind::Whitespace || line_breaks(&t.value) > 1 {
            break;
        }
        j += 1;
    }
    (j - 1, empty)
}

/// Line breaks in v, with "\r\n" as one.
fn line_breaks(v: &[u8]) -> usize {
    let crlf = v.windows(2).filter(|w| w == b"\r\n").count();
    v.iter().filter(|c| matches!(c, b'\n' | b'\r')).count() - crlf
}
