use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the whitespace before the parenthesis of a call: "foo ()" -> "foo()".
pub struct NoSpacesAfterFunctionName;

impl Fixer for NoSpacesAfterFunctionName {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\NoSpacesAfterFunctionNameFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/NoSpacesAfterFunctionNameFixer.php")
    }

    fn priority(&self) -> i32 {
        3
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 1;
        while i < s.len() {
            if s.is_punct(Some(i), b"(")
                && s.kind(i - 1) == Kind::Whitespace
                && s.prev_non_whitespace(i)
                    .is_some_and(|callee| is_call(s, callee, i))
            {
                s.remove_at(i - 1);
                changed = true;
                continue;
            }
            i += 1;
        }
        changed
    }
}

fn is_call(s: &Stream, callee: usize, open: usize) -> bool {
    let t = s.at(callee);
    match t.kind {
        Kind::Variable => true,
        Kind::Keyword => match t.value.to_ascii_lowercase().as_slice() {
            b"array" | b"empty" | b"isset" | b"list" | b"unset" => true,
            // "echo ($a) . $b;" groups an expression, "echo ($a);" does not
            b"echo" | b"print" | b"include" | b"include_once" | b"require" | b"require_once" => s
                .match_forward(open)
                .and_then(|close| s.next_meaningful(close))
                .is_none_or(|next| s.is_punct(Some(next), b";")),
            _ => false,
        },
        Kind::Ident => {
            let before = s.prev_meaningful(callee);
            let yields_from =
                t.value.eq_ignore_ascii_case(b"from") && s.is_keyword(before, b"yield");
            !s.is_keyword(before, b"function") && !yields_from
        }
        Kind::Punct => match t.value.as_slice() {
            b")" => !closes_cast(s, callee) && !closes_instantiation(s, callee),
            b"]" => s
                .match_backward(callee)
                .is_some_and(|o| !opens_array_literal(s, o)),
            // only a dynamic variable "${'name'} ()"
            b"}" => s
                .match_backward(callee)
                .is_some_and(|o| o >= 1 && s.at(o - 1).is(Kind::Variable, b"$")),
            _ => false,
        },
        _ => false,
    }
}

fn closes_cast(s: &Stream, close: usize) -> bool {
    let Some(open) = s.match_backward(close) else {
        return false;
    };
    // a cast holds its type and spaces or tabs, no line break
    s.is_cast_paren(open) && !s.tokens()[open..close].iter().any(|t| t.has_newline())
}

/// The ")" at close ends "(new Foo)", a custom token in PHP-CS-Fixer.
pub(super) fn closes_instantiation(s: &Stream, close: usize) -> bool {
    let Some(open) = s.match_backward(close) else {
        return false;
    };
    if !s.is_keyword(s.next_meaningful(open), b"new") {
        return false;
    }
    let Some(p) = s.prev_meaningful(open) else {
        return true;
    };
    let t = s.at(p);
    match t.kind {
        Kind::Ident | Kind::Variable => false,
        Kind::Punct => match t.value.as_slice() {
            b"]" => false,
            b")" => closes_cast(s, p),
            _ => true,
        },
        Kind::Keyword => !matches!(
            t.value.to_ascii_lowercase().as_slice(),
            b"array"
                | b"class"
                | b"elseif"
                | b"for"
                | b"foreach"
                | b"if"
                | b"static"
                | b"switch"
                | b"while"
        ),
        _ => true,
    }
}

pub(super) fn opens_array_literal(s: &Stream, open: usize) -> bool {
    let Some(p) = s.prev_meaningful(open) else {
        return true;
    };
    let t = s.at(p);
    match t.kind {
        Kind::Variable | Kind::Ident | Kind::String | Kind::Number => false,
        Kind::Punct => match t.value.as_slice() {
            b")" => s.match_backward(p).is_some_and(|o| s.is_cast_paren(o)),
            b"]" | b"}" => false,
            _ => true,
        },
        _ => true,
    }
}
