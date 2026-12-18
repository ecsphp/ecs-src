use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Converts "array(1, 2)" to "[1, 2]".
pub struct ArraySyntax;

impl Fixer for ArraySyntax {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/ArraySyntaxFixer.php")
    }

    fn priority(&self) -> i32 {
        37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        to_brackets(s, b"array")
    }
}

/// Rewrites every "word(...)" construct to "[...]".
pub(super) fn to_brackets(s: &mut Stream, word: &[u8]) -> bool {
    let mut changed = false;
    for i in 0.. {
        if i >= s.len() {
            break;
        }
        if s.is_keyword(Some(i), word)
            && let Some(open) = s
                .next_non_whitespace(i)
                .filter(|&n| s.is_punct(Some(n), b"("))
            && let Some(close) = s.match_forward(open)
        {
            s.set_value(close, b"]");
            s.set_value(open, b"[");
            s.replace_range(i, open - 1, Vec::new());
            changed = true;
        }
    }
    changed
}
