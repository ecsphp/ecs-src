use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes single-line whitespace just inside an array: "[ 1, 2 ]" -> "[1, 2]".
pub struct TrimArraySpaces;

impl Fixer for TrimArraySpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\TrimArraySpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/TrimArraySpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            let opens_array = (s.is_punct(Some(i), b"[") && !s.is_offset_open(i))
                || (s.is_punct(Some(i), b"(") && s.is_keyword(s.prev_meaningful(i), b"array"));
            if !opens_array {
                continue;
            }
            let Some(mut close) = s.match_forward(i) else {
                continue;
            };
            // a space after a trailing comma ("1, ]") stays
            if close - 1 > i && s.is_inline_space(close - 1) && !s.is_punct(Some(close - 2), b",") {
                s.remove_at(close - 1);
                close -= 1;
                changed = true;
            }
            if clears_after_open(s, i, close) {
                s.remove_at(i + 1);
                changed = true;
            }
        }
        changed
    }
}

/// The space before a line comment that shares its line with the opener stays.
fn clears_after_open(s: &Stream, open: usize, close: usize) -> bool {
    if !s.is_inline_space(open + 1) {
        return false;
    }
    let next = open + 2;
    if !s.at(next).is_comment() || s.at(next).value.starts_with(b"/*") {
        return true;
    }
    let last = if s.kind(close - 1) == Kind::Whitespace {
        close - 2
    } else {
        close - 1
    };
    next == last || s.is_inline_space(next + 1)
}
