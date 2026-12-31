use crate::calls::{ident, punct, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Turns closures that only return a value into arrow functions.
pub struct UseArrowFunctions;

impl Fixer for UseArrowFunctions {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\UseArrowFunctionsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/UseArrowFunctionsFixer.php")
    }

    fn priority(&self) -> i32 {
        32
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = s.len();
        while i > 1 {
            i -= 1;
            // constant expressions allow closures, but no arrow functions
            if let Some(start) = s.attribute_start_of(i) {
                i = start;
            } else if s.is_keyword(Some(i), b"function")
                && let Some(closure) = returning_closure(s, i)
            {
                to_arrow_function(s, i, &closure);
                changed = true;
            }
        }
        s.clear_empty_tokens();
        changed
    }
}

struct Closure {
    /// "use (...)" with the space before it
    import: Option<(usize, usize)>,
    open: usize,
    keyword: usize,
    semicolon: usize,
    close: usize,
}

fn returning_closure(s: &Stream, i: usize) -> Option<Closure> {
    let mut parameters = s.next_meaningful(i)?;
    if s.is_punct(Some(parameters), b"&") {
        parameters = s.next_meaningful(parameters)?;
    }
    if !s.is_punct(Some(parameters), b"(") {
        return None;
    }
    let mut next = s.next_meaningful(s.match_forward(parameters)?)?;
    let mut import = None;
    if s.is_keyword(Some(next), b"use") {
        let start = next - usize::from(s.kind(next - 1) == Kind::Whitespace);
        let end = s.match_forward(s.next_meaningful(next)?)?;
        if (next..end).any(|j| s.is_punct(Some(j), b"&")) {
            return None;
        }
        import = Some((start, end));
        next = s.next_meaningful(end)?;
    }
    let open = if s.is_punct(Some(next), b"{") {
        next
    } else {
        s.next_punct(next, &[b"{"])?
    };
    let after_space = |j: usize| {
        let is_space = s.tokens().get(j)?.kind == Kind::Whitespace;
        Some(j + usize::from(is_space)).filter(|&j| j < s.len())
    };
    let keyword = after_space(open + 1).filter(|&j| s.is_keyword(Some(j), b"return"))?;
    let semicolon = (keyword..s.len())
        .find(|&j| {
            s.is_punct(Some(j), b";") || (s.is_punct(Some(j), b"{") && !is_dynamic_name(s, j))
        })
        .filter(|&j| s.is_punct(Some(j), b";"))?;
    let close = after_space(semicolon + 1).filter(|&j| s.is_punct(Some(j), b"}"))?;
    if is_pipe_operand(s, i, close) {
        return None;
    }
    // the included file sees all variables of the arrow function's scope
    const INCLUDES: &[&[u8]] = &[b"include", b"include_once", b"require", b"require_once"];
    if import.is_some() && (keyword..semicolon).any(|j| s.is_any_keyword(Some(j), INCLUDES)) {
        return None;
    }
    Some(Closure {
        import,
        open,
        keyword,
        semicolon,
        close,
    })
}

/// "{" of "$a->{$b}", "A::{$b}()" and "${$b}"
fn is_dynamic_name(s: &Stream, brace: usize) -> bool {
    let before = s.prev_meaningful(brace);
    s.is_any_punct(before, &[b"->", b"?->", b"::"])
        || before.is_some_and(|i| s.at(i).is(Kind::Variable, b"$"))
}

/// An arrow function would take the rest of the chain on the left of "|>", and
/// needs parentheses on the right of it.
fn is_pipe_operand(s: &Stream, function: usize, close: usize) -> bool {
    if s.is_punct(s.next_meaningful(close), b"|>") {
        return true;
    }
    let mut prev = s.prev_meaningful(function);
    while let Some(p) = prev {
        if s.is_keyword(Some(p), b"static") {
            prev = s.prev_meaningful(p);
        } else if let Some(start) = s.attribute_start_of(p) {
            prev = s.prev_meaningful(start);
        } else {
            break;
        }
    }
    s.is_punct(prev, b"|>")
}

fn to_arrow_function(s: &mut Stream, i: usize, closure: &Closure) {
    let mut arrow = vec![punct(b"=>")];
    if s.next_meaningful(closure.keyword) == Some(closure.semicolon) {
        arrow.extend([space(), ident(b"null")]);
    }
    for j in closure.semicolon..closure.close {
        s.clear(j);
    }
    s.clear_and_merge_space(closure.close);
    for j in closure.open + 1..=closure.keyword {
        s.clear(j);
    }
    s.replace_range(closure.open, closure.open, arrow);
    if let Some((start, end)) = closure.import {
        for j in start..=end {
            s.clear(j);
        }
    }
    s.set(i, Token::new(Kind::Keyword, b"fn"));
}
