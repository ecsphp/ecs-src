use super::binary_operator_spaces::is_binary_operator;
use super::short_operator::{has_plain_target, shorten};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Uses the short assignment for targets other than a plain variable:
/// "$a[0] = $a[0] + 1;" -> "$a[0] += 1;".
#[derive(Default)]
pub struct LongToShorthandOperatorForComplexTargets {}

impl Fixer for LongToShorthandOperatorForComplexTargets {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\LongToShorthandOperatorForComplexTargetsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/LongToShorthandOperatorForComplexTargetsFixer.php")
    }

    fn priority(&self) -> i32 {
        17
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        const OPERATORS: &[&[u8]] = &[b"+", b"-", b"*", b"/", b".", b"%", b"&", b"|", b"^"];
        shorten(s, |s, i| {
            s.is_any_punct(Some(i), OPERATORS) && !has_plain_target(s, i) && ends_statement(s, i)
        })
    }
}

/// Like LongToShorthandOperatorFixer::isOperatorTokenCandidate(): nothing
/// binds weaker than the operator at i up to the end of the statement.
fn ends_statement(s: &Stream, i: usize) -> bool {
    let mut next = s.next_meaningful(i);
    while let Some(k) = next {
        if s.kind(k) == Kind::CloseTag || s.is_any_punct(Some(k), &[b";", b")", b"]", b"}"]) {
            return true;
        }
        if s.is_punct(Some(k), b"?") || s.is_keyword(Some(k), b"instanceof") {
            return false;
        }
        if s.is_any_punct(Some(k), &[b"(", b"[", b"{"]) {
            next = s.match_forward(k).and_then(|end| s.next_meaningful(end));
            continue;
        }
        if is_binary_operator(s, k) {
            return false;
        }
        next = s.next_meaningful(k);
    }
    false
}
