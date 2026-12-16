use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::{cast_close, width};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts one space after a cast: "(int)$a" to "(int) $a".
pub struct SpaceAfterCastSniff;

impl Fixer for SpaceAfterCastSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterCastSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Formatting/SpaceAfterCastSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if let Some(close) = cast_close(s, i) {
                changed |= put_space_after(s, close);
                i = close;
            }
            i += 1;
        }
        changed
    }
}

pub(super) fn put_space_after(s: &mut Stream, i: usize) -> bool {
    let Some(next) = s.next_meaningful(i) else {
        return false;
    };
    if next == i + 1 {
        s.insert_at(next, Token::new(Kind::Whitespace, b" "));
        return true;
    }
    // a comment stays where it is
    if next != i + 2 || s.kind(i + 1) != Kind::Whitespace {
        return false;
    }
    if !s.at(i + 1).value.contains(&b'\n') && width(s, i + 1) == 1 {
        return false;
    }
    s.set_value(i + 1, b" ");
    true
}
