use super::no_whitespace_before_comma_in_array::is_construct;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Lowercases PHP keywords (FUNCTION -> function).
pub struct LowercaseKeywords;

impl Fixer for LowercaseKeywords {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\LowercaseKeywordsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/LowercaseKeywordsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if !t.value.iter().any(u8::is_ascii_uppercase) || !is_keyword(s, i) {
                continue;
            }
            let lower = t.value.to_ascii_lowercase();
            s.set_value(i, lower);
            changed = true;
        }
        changed
    }
}

/// The lexer reads eval, exit and die as names, and the name of a namespace as
/// a keyword.
fn is_keyword(s: &Stream, i: usize) -> bool {
    let is_named = |words: &[&[u8]]| words.iter().any(|w| s.at(i).value.eq_ignore_ascii_case(w));
    match s.kind(i) {
        Kind::Keyword => !s.is_keyword(s.prev_meaningful(i), b"namespace"),
        Kind::Ident if is_named(&[b"class"]) => s.is_punct(s.prev_meaningful(i), b"::"),
        Kind::Ident => is_named(&[b"eval", b"exit", b"die"]) && is_construct(s, i),
        _ => false,
    }
}
