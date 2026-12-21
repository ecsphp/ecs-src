use crate::calls::punct;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Uses "&&" and "||" instead of "and" and "or".
pub struct LogicalOperators;

impl Fixer for LogicalOperators {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\LogicalOperatorsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/LogicalOperatorsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_any_word(&[b"and", b"or"])
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if !s.is_any_keyword(Some(i), &[b"and", b"or"]) || is_name(s, i) {
                continue;
            }
            let is_and = s.at(i).value.eq_ignore_ascii_case(b"and");
            s.set(i, punct(if is_and { b"&&" } else { b"||" }));
            changed = true;
        }
        changed
    }
}

/// The word names an argument, a constant, an enum case or a method.
fn is_name(s: &Stream, i: usize) -> bool {
    let next = s.next_meaningful(i);
    let before = s.prev_meaningful(i);
    let before_that = before.and_then(|p| s.prev_meaningful(p));
    s.is_any_punct(next, &[b":", b"="])
        || s.is_keyword(next, b"as")
        || s.is_any_keyword(before, &[b"case", b"as"])
        || (s.is_punct(before, b"&") && s.is_keyword(before_that, b"function"))
        || (before.is_some_and(|p| s.kind(p) == Kind::Keyword) && s.is_keyword(before_that, b"as"))
}
