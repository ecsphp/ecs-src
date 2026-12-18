use crate::calls::space;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts one space after "!": "!$a" -> "! $a".
pub struct NotOperatorWithSuccessorSpace;

impl Fixer for NotOperatorWithSuccessorSpace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\NotOperatorWithSuccessorSpaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/NotOperatorWithSuccessorSpaceFixer.php")
    }

    fn priority(&self) -> i32 {
        -10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len().saturating_sub(1)).rev() {
            if !s.is_punct(Some(i), b"!") {
                continue;
            }
            if s.kind(i + 1) != Kind::Whitespace {
                s.insert_at(i + 1, space());
                changed = true;
            } else if s.at(i + 1).value != b" " {
                s.set(i + 1, space());
                changed = true;
            }
        }
        changed
    }
}
