use crate::array_items::{break_brackets, has_key, is_array_literal, opens_array};
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;

/// Puts the brackets of an array with keys on their own lines.
pub struct ArrayOpenerAndCloserNewline;

impl Fixer for ArrayOpenerAndCloserNewline {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayOpenerAndCloserNewlineFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}ArrayNotation/ArrayOpenerAndCloserNewlineFixer.php")
    }

    fn priority(&self) -> i32 {
        34
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for open in (0..s.len()).rev() {
            if !s.is_punct(Some(open), b"[") {
                continue;
            }
            let Some(close) = s.match_forward(open) else {
                continue;
            };
            let starts_with_array = s
                .next_meaningful(open)
                .is_some_and(|first| opens_array(s, first));
            if !starts_with_array && has_key(s, open, close) && is_array_literal(s, open) {
                changed |= break_brackets(s, open, close);
            }
        }
        changed
    }
}
