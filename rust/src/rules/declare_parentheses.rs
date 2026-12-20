use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes whitespace around the parentheses of a declare header.
pub struct DeclareParentheses;

impl Fixer for DeclareParentheses {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\DeclareParenthesesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/DeclareParenthesesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_keyword(Some(i), b"declare")
                && let Some(open) = s
                    .next_non_whitespace(i)
                    .filter(|&n| s.is_punct(Some(n), b"("))
                && let Some(close) = s.match_forward(open)
            {
                // high to low, so the indexes stay valid
                for (j, inside) in [
                    (close - 1, close - 1 > open),
                    (open + 1, open + 2 < close),
                    (open - 1, open - 1 > i),
                ] {
                    if inside && s.kind(j) == Kind::Whitespace {
                        s.remove_at(j);
                        changed = true;
                    }
                }
            }
            i += 1;
        }
        changed
    }
}
