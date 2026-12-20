use super::slevomat_new_with_parentheses::class_end;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;

/// "new Foo()" -> "new Foo"
pub struct NewWithoutParentheses;

impl Fixer for NewWithoutParentheses {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\NewWithoutParenthesesSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/NewWithoutParenthesesSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let found: Vec<(usize, usize)> = code_tokens(s)
            .into_iter()
            .filter(|&i| s.is_keyword(Some(i), b"new"))
            .filter_map(|i| empty_parentheses(s, class_end(s, i)?))
            .collect();
        for &(open, close) in found.iter().rev() {
            s.remove_at(close);
            s.remove_at(open);
        }
        !found.is_empty()
    }
}

/// The "()" after the token at i, when nothing is called or read on the result.
fn empty_parentheses(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let open = s
        .next_meaningful(i)
        .filter(|&open| s.is_punct(Some(open), b"("))?;
    let close = s.match_forward(open)?;
    let is_used = s.is_any_punct(
        s.next_meaningful(close),
        &[b"->", b"?->", b"::", b"[", b"("],
    );
    (s.next_non_whitespace(open) == Some(close) && !is_used).then_some((open, close))
}
