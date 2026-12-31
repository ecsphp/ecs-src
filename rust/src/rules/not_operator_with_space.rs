use crate::calls::space;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts a space on both sides of "!": "if (!$a)" -> "if ( ! $a)".
pub struct NotOperatorWithSpace;

impl Fixer for NotOperatorWithSpace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\NotOperatorWithSpaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/NotOperatorWithSpaceFixer.php")
    }

    fn priority(&self) -> i32 {
        -10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        s.fold_tag_space();
        for i in (0..s.len()).rev() {
            if !s.is_punct(Some(i), b"!") {
                continue;
            }
            if i + 1 >= s.len() || s.kind(i + 1) != Kind::Whitespace {
                s.insert_at(i + 1, space());
                changed = true;
            }
            if i > 0 && s.kind(i - 1) != Kind::Whitespace {
                s.insert_at(i, space());
                changed = true;
            }
        }
        s.unfold_tag_space();
        changed
    }
}
