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
            let Some(j) = s
                .prev_non_whitespace(i)
                .filter(|&j| s.is_punct(Some(j), b"!"))
            else {
                continue;
            };
            let mut cast = vec![
                Token::new(Kind::Punct, b"("),
                Token::new(Kind::Ident, b"bool"),
                Token::new(Kind::Punct, b")"),
            ];
            if i + 1 < s.len() && s.kind(i + 1) != Kind::Whitespace {
                cast.push(Token::new(Kind::Whitespace, b" "));
            }
            s.replace_range(j, i, cast);
            changed = true;
            i = j;
        }
        changed
    }
}
