use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Replaces an assigned "(unset)" cast with null: "$a = (unset) $b;" -> "$a = null;".
pub struct NoUnsetCast;

impl Fixer for NoUnsetCast {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\CastNotation\NoUnsetCastFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}CastNotation/NoUnsetCastFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"unset")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            let Some((assign, variable)) = unset_cast(s, i) else {
                continue;
            };
            let mut items = Vec::new();
            if s.kind(assign + 1) != Kind::Whitespace {
                items.push(Token::new(Kind::Whitespace, b" "));
            }
            items.push(Token::new(Kind::Ident, b"null"));
            s.replace_range(i, variable, items);
            changed = true;
        }
        changed
    }
}

/// The "=" before and the variable after an "(unset)" cast at i, when the cast
/// variable is the whole assigned value.
fn unset_cast(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let cast_type = s.cast_type_at(i)?;
    if !s.at(cast_type).value.eq_ignore_ascii_case(b"unset") {
        return None;
    }
    let assign = s
        .prev_non_whitespace(i)
        .filter(|&p| s.is_punct(Some(p), b"="))?;
    let close = s.next_non_whitespace(cast_type)?;
    let variable = s
        .next_non_whitespace(close)
        .filter(|&n| s.kind(n) == Kind::Variable)?;
    let end = s.next_non_whitespace(variable)?;
    (s.kind(end) == Kind::CloseTag || s.is_punct(Some(end), b";")).then_some((assign, variable))
}
