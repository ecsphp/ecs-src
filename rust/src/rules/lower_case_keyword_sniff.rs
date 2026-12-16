use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::is_exact_name;
use crate::stream::Stream;
use crate::token::Kind;

/// Lowercases keywords, with exit, eval, self and parent: "ForEach" to "foreach".
pub struct LowerCaseKeywordSniff;

impl Fixer for LowerCaseKeywordSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseKeywordSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/PHP/LowerCaseKeywordSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if !t.value.iter().any(u8::is_ascii_uppercase) {
                continue;
            }
            let mut lower = t.value.to_ascii_lowercase();
            let is_keyword = match t.kind {
                // "array" is a name when it is a type
                Kind::Keyword => lower != b"array" || s.is_punct(s.next_meaningful(i), b"("),
                Kind::Ident => is_keyword_name(s, i, &lower),
                _ => false,
            };
            if !is_keyword || is_exact_name(s, i) {
                continue;
            }
            // keeps the comment in "yield /* Why */ from"
            if lower.starts_with(b"yield") && lower.len() > 5 {
                let from = lower.len() - 4;
                lower[5..from].copy_from_slice(&t.value[5..from]);
            }
            if lower != t.value {
                s.set_value(i, lower);
                changed = true;
            }
        }
        changed
    }
}

/// Names that PHP_CodeSniffer takes for keywords, unless they name a member.
fn is_keyword_name(s: &Stream, i: usize, lower: &[u8]) -> bool {
    matches!(lower, b"exit" | b"die" | b"eval" | b"self" | b"parent")
        && s.prev_non_whitespace(i).is_none_or(|p| {
            !matches!(
                s.at(p).value.to_ascii_lowercase().as_slice(),
                b"->" | b"?->" | b"::" | b"function" | b"const" | b"\\"
            )
        })
}
