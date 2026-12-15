use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes single-line whitespace just inside parentheses: "( $a )" -> "($a)".
pub struct SpacesInsideParentheses;

impl Fixer for SpacesInsideParentheses {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\SpacesInsideParenthesesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/SpacesInsideParenthesesFixer.php")
    }

    fn priority(&self) -> i32 {
        3
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            // the space before a trailing comment stays
            if s.is_punct(Some(i), b"(")
                && s.is_inline_space(i + 1)
                && !s.tokens().get(i + 2).is_some_and(|t| t.is_comment())
                && !opens_array(s, i)
            {
                s.remove_at(i + 1);
                changed = true;
            }
            if s.is_punct(Some(i), b")")
                && i > 0
                && s.kind(i - 1) == Kind::Whitespace
                && !s.at(i - 1).has_newline()
                && !s.match_backward(i).is_some_and(|open| opens_array(s, open))
                && !s.is_punct(s.prev_meaningful(i), b",")
            {
                s.remove_at(i - 1);
                i -= 1;
                changed = true;
            }
            i += 1;
        }
        changed
    }
}

fn opens_array(s: &Stream, open: usize) -> bool {
    s.is_keyword(s.prev_meaningful(open), b"array")
}
