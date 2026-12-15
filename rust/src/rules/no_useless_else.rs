use super::no_superfluous_elseif::is_superfluous_else;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes an else that is empty, or that follows only branches that exit.
pub struct NoUselessElse;

impl Fixer for NoUselessElse {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\NoUselessElseFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/NoUselessElseFixer.php")
    }

    fn priority(&self) -> i32 {
        39
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.is_keyword(Some(i), b"else")
                && let Some(next) = s.next_meaningful(i)
                && !s.is_punct(Some(next), b":")
                && !s.is_keyword(Some(next), b"if")
                && (is_empty(s, next) || (is_superfluous_else(s, i) && !declares_symbol(s, next)))
            {
                clear_else(s, i);
                changed = true;
            }
        }
        s.clear_empty_tokens();
        changed
    }
}

/// The body of the else is "{}" or ";", and no else of an outer if follows.
fn is_empty(s: &Stream, body: usize) -> bool {
    let end = if s.is_punct(Some(body), b"{") {
        s.match_forward(body)
            .filter(|&close| s.next_meaningful(body) == Some(close))
    } else {
        (s.is_punct(Some(body), b";") || s.kind(body) == Kind::CloseTag).then_some(body)
    };
    end.is_some_and(|end| !s.is_any_keyword(s.next_meaningful(end), &[b"else", b"elseif"]))
}

/// The block declares a function or class, which would no longer be conditional.
fn declares_symbol(s: &Stream, body: usize) -> bool {
    if !s.is_punct(Some(body), b"{") {
        return false;
    }
    let close = s.match_forward(body).unwrap_or(body);
    (body + 1..close).any(|i| {
        let next = s.next_meaningful(i);
        if next.is_some_and(|n| s.is_named_argument_colon(n)) {
            return false;
        }
        if s.is_keyword(Some(i), b"function") {
            let name = next
                .filter(|_| s.is_punct(next, b"&"))
                .map_or(next, |amp| s.next_meaningful(amp));
            return !s.is_punct(name, b"(");
        }
        if s.is_keyword(Some(i), b"enum") {
            return next.is_some_and(|n| s.kind(n) == Kind::Ident);
        }
        s.is_class_like(i) && !s.is_anonymous_class(i)
    })
}

/// Clears the else and the braces of its body.
fn clear_else(s: &mut Stream, i: usize) {
    s.clear_and_merge_space(i);
    let Some(open) = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"{")) else {
        return;
    };
    if let Some(close) = s.match_forward(open) {
        s.clear_and_merge_space(close);
    }
    s.clear_and_merge_space(open);
}
