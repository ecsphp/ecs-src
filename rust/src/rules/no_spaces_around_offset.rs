use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes spaces around and just inside an offset: "$a [ 0 ]" -> "$a[0]".
pub struct NoSpacesAroundOffset;

impl Fixer for NoSpacesAroundOffset {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\NoSpacesAroundOffsetFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/NoSpacesAroundOffsetFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_punct(Some(i), b"[")
                && s.is_offset_open(i)
                && let Some(close) = s.match_forward(i)
            {
                if close - 1 > i && s.is_inline_space(close - 1) {
                    s.remove_at(close - 1);
                    changed = true;
                }
                if s.is_inline_space(i + 1) {
                    s.remove_at(i + 1);
                    changed = true;
                }
                if i > 0 && s.kind(i - 1) == Kind::Whitespace {
                    s.remove_at(i - 1);
                    i -= 1;
                    changed = true;
                }
            }
            i += 1;
        }
        changed
    }
}
