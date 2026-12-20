use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;

/// Splits "elseif" into "else if".
pub struct ElseIfDeclarationSniff;

impl Fixer for ElseIfDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ElseIfDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/ControlStructures/ElseIfDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.is_keyword(Some(i), b"elseif") && !has_colon_body(s, i) {
                s.set_value(i, b"else if");
                changed = true;
            }
        }
        changed
    }
}

/// PHP has no "else if (...):".
fn has_colon_body(s: &Stream, i: usize) -> bool {
    s.next_meaningful(i)
        .and_then(|open| s.match_forward(open))
        .is_some_and(|close| s.is_punct(s.next_meaningful(close), b":"))
}
