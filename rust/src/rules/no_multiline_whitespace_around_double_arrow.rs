use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Collapses whitespace with a line break around "=>" to a single space, unless
/// a line comment comes before it or any comment after.
pub struct NoMultilineWhitespaceAroundDoubleArrow;

impl Fixer for NoMultilineWhitespaceAroundDoubleArrow {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\NoMultilineWhitespaceAroundDoubleArrowFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/NoMultilineWhitespaceAroundDoubleArrowFixer.php")
    }

    fn priority(&self) -> i32 {
        31
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if !s.is_punct(Some(i), b"=>") {
                continue;
            }
            let line_comment_before = i >= 2
                && s.kind(i - 2) == Kind::Comment
                && (s.at(i - 2).value.starts_with(b"//") || s.at(i - 2).value.starts_with(b"#"));
            if i >= 1 && !line_comment_before {
                changed |= collapse(s, i - 1);
            }
            if i + 1 < s.len() && !s.tokens().get(i + 2).is_some_and(|t| t.is_comment()) {
                changed |= collapse(s, i + 1);
            }
        }
        changed
    }
}

fn collapse(s: &mut Stream, i: usize) -> bool {
    let multiline = s.kind(i) == Kind::Whitespace && s.at(i).has_newline();
    if multiline {
        s.set_value(i, b" ");
    }
    multiline
}
