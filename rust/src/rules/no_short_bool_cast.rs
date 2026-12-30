use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Rewrites the double-not cast: "!!$x" -> "(bool) $x".
pub struct NoShortBoolCast;

impl Fixer for NoShortBoolCast {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\CastNotation\NoShortBoolCastFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}CastNotation/NoShortBoolCastFixer.php")
    }

    fn priority(&self) -> i32 {
        -9
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = s.len();
        while i > 1 {
            i -= 1;
            if !s.is_punct(Some(i), b"!") {
                continue;
            }
            let Some(start) = s.prev_meaningful(i) else {
                continue;
            };
            // PHP-CS-Fixer does not look at the first token after the opening tag
            let is_first =
                start == 2 && s.kind(0) == Kind::OpenTag && s.space_after_tag(1).is_empty();
            if !s.is_punct(Some(start), b"!") || is_first {
                i = start + 1;
                continue;
            }
            // comments stay, with the space after them
            let mut cast: Vec<Token> = (start..=i)
                .filter(|&j| {
                    s.at(j).is_comment()
                        || (s.kind(j) == Kind::Whitespace && s.at(j - 1).is_comment())
                })
                .map(|j| s.at(j).clone())
                .collect();
            cast.extend([
                Token::new(Kind::Punct, b"("),
                Token::new(Kind::Ident, b"bool"),
                Token::new(Kind::Punct, b")"),
            ]);
            s.replace_range(start, i, cast);
            changed = true;
            i = start;
        }
        changed
    }
}
