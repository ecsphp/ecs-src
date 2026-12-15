use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::trim_space;
use crate::token::{Kind, Token};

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
        let mut i = 0;
        while i < s.len() {
            if s.kind(i) != Kind::Comment {
                i += 1;
                continue;
            }
            let (end, empty) = comment_block(s, i);
            if !empty {
                i = end + 1;
                continue;
            }
            // clear the block and merge the whitespace around it
            let lo = if i > 0 && s.kind(i - 1) == Kind::Whitespace {
                i - 1
            } else {
                i
            };
            let hi = if end + 1 < s.len() && s.kind(end + 1) == Kind::Whitespace {
                end + 1
            } else {
                end
            };
            let merged: Vec<u8> = s.tokens()[lo..=hi]
                .iter()
                .filter(|t| t.kind == Kind::Whitespace)
                .flat_map(|t| t.value.iter().copied())
                .collect();
            let replacement = if merged.is_empty() {
                Vec::new()
            } else {
                vec![Token::new(Kind::Whitespace, merged)]
            };
            s.replace_range(lo, hi, replacement);
            changed = true;
            i = lo + 1;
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
        Style::SlashAsterisk => v[2..].strip_suffix(b"*/").unwrap_or(&v[2..]),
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
