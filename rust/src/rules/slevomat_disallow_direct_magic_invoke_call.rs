use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::Kind;

/// Converts "$a->__invoke()" to "$a()".
pub struct DisallowDirectMagicInvokeCall;

impl Fixer for DisallowDirectMagicInvokeCall {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\PHP\DisallowDirectMagicInvokeCallSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/PHP/DisallowDirectMagicInvokeCallSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut calls = Vec::new();
        for i in code_tokens(s) {
            if s.kind(i) == Kind::Ident
                && s.at(i).value.eq_ignore_ascii_case(b"__invoke")
                && let Some(open) = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"("))
                && let Some(arrow) = s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"->"))
                && s.prev_meaningful(arrow).is_some_and(|p| is_callee(s, p))
            {
                calls.push(arrow..open);
            }
        }
        for j in calls.iter().cloned().flatten() {
            s.clear(j);
        }
        if !calls.is_empty() {
            relex(s);
        }
        !calls.is_empty()
    }
}

/// "(" after the expression that ends at i calls its value. After "$a->b" it
/// would call a method, after "A::$b" too.
fn is_callee(s: &Stream, i: usize) -> bool {
    if s.kind(i) == Kind::Variable {
        let prev = s.prev_meaningful(i);
        return !s.is_any_punct(prev, &[b"->", b"?->", b"::"]) && !s.is_keyword(prev, b"new");
    }
    if s.is_punct(Some(i), b")") {
        return s.match_backward(i).is_some_and(|open| {
            let mut name = s.prev_meaningful(open);
            while let Some(n) = name {
                if s.kind(n) != Kind::Ident && !s.is_punct(name, b"\\") {
                    break;
                }
                name = s.prev_meaningful(n);
            }
            // "new Foo()->__invoke()" has no short form without parentheses
            !s.is_any_keyword(name, &[b"new", b"class"])
        });
    }
    s.is_punct(Some(i), b"]")
}
