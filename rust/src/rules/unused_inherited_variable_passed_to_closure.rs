use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::{Kind, Part, Token, split_binary_prefix};

/// Removes variables from the "use (...)" of a closure that does not use them.
pub struct UnusedInheritedVariablePassedToClosure;

impl Fixer for UnusedInheritedVariablePassedToClosure {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\UnusedInheritedVariablePassedToClosureSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/UnusedInheritedVariablePassedToClosureSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        while let Some((import, variable)) = code_tokens(s)
            .into_iter()
            .find_map(|i| Some((i, unused_import(s, i)?)))
        {
            remove(s, import, variable);
            relex(s);
            changed = true;
        }
        changed
    }
}

/// A variable in the list of the "use" at i that the closure does not use.
fn unused_import(s: &Stream, i: usize) -> Option<usize> {
    let open = s
        .next_meaningful(i)
        .filter(|&n| s.is_keyword(Some(i), b"use") && s.is_punct(Some(n), b"("))?;
    let close = s.match_forward(open)?;
    let body = s.next_punct(close, &[b"{"])?;
    let end = s.match_forward(body)?;
    (open..close)
        .find(|&v| s.kind(v) == Kind::Variable && !uses_variable(s, body + 1, end, &s.at(v).value))
}

/// The code in from..to uses the variable, or can use any.
fn uses_variable(s: &Stream, from: usize, to: usize, name: &[u8]) -> bool {
    let mut i = from;
    while i < to {
        let t = s.at(i);
        match t.kind {
            // "$$name"
            Kind::Variable if t.value == b"$" => return true,
            Kind::Variable if t.value == name => {
                let is_property =
                    s.is_punct(i.checked_sub(1), b"::") && !s.is_punct(s.next_meaningful(i), b"(");
                if !is_property {
                    return true;
                }
            }
            Kind::String if names_variable(t, name) => return true,
            Kind::Ident if names_scope(s, i, name) => return true,
            Kind::Keyword
                if s.is_any_keyword(
                    Some(i),
                    &[
                        b"eval",
                        b"include",
                        b"include_once",
                        b"require",
                        b"require_once",
                    ],
                ) =>
            {
                return true;
            }
            // parameters are other variables, and so is all in the body of a function
            Kind::Keyword if s.is_any_keyword(Some(i), &[b"function", b"fn"]) => {
                let open = s.next_punct(i, &[b"(", b"{", b";"]);
                let close = open
                    .filter(|_| s.is_punct(open, b"("))
                    .and_then(|open| s.match_forward(open));
                i = close.unwrap_or(i);
            }
            Kind::Punct
                if t.value == b"{"
                    && s.brace_owner(i)
                        .is_some_and(|owner| s.is_keyword(Some(owner), b"function")) =>
            {
                i = s.match_forward(i).unwrap_or(i);
            }
            _ => {}
        }
        i += 1;
    }
    false
}

/// "compact('a')", also with names that are not known, and "get_defined_vars()"
fn names_scope(s: &Stream, i: usize, name: &[u8]) -> bool {
    let function = &s.at(i).value;
    let open = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"("));
    let Some((open, close)) = open.and_then(|open| Some((open, s.match_forward(open)?))) else {
        return false;
    };
    if function.eq_ignore_ascii_case(b"get_defined_vars") {
        return true;
    }
    function.eq_ignore_ascii_case(b"compact")
        && (open + 1..close).any(|j| {
            let t = s.at(j);
            if t.is_literal() {
                return t.value.get(1..t.value.len() - 1) == Some(&name[1..]);
            }
            !t.is_trivia() && !s.is_any_punct(Some(j), &[b",", b"[", b"]"])
        })
}

/// A string with variables has the variable in it, also as "\$a" or "${a}".
fn names_variable(t: &Token, name: &[u8]) -> bool {
    let (_, text) = split_binary_prefix(&t.value);
    let is_heredoc = t.starts_heredoc();
    if t.part == Part::Whole
        && (text.starts_with(b"'")
            || (is_heredoc && text[3..].trim_ascii_start().starts_with(b"'")))
    {
        return false;
    }
    // the lexer leaves "${a}" in the string
    let braced = [b"${", &name[1..]].concat();
    let plain = (t.part != Part::Whole || is_heredoc).then_some(name);
    plain.into_iter().chain([braced.as_slice()]).any(|name| {
        let ends = |at: usize| {
            let next = t.value.get(at + name.len());
            !next.is_some_and(|&c| c == b'_' || c >= 0x80 || c.is_ascii_alphanumeric())
        };
        t.value
            .windows(name.len())
            .enumerate()
            .any(|(at, v)| v == name && ends(at))
    })
}

/// Removes the variable and the comma next to it, or the whole "use (...)".
fn remove(s: &mut Stream, import: usize, variable: usize) {
    let mut start = variable;
    while !s.is_punct(Some(start - 1), b"(") {
        start -= 1;
        if s.is_punct(Some(start), b",") {
            break;
        }
    }
    let mut end = variable;
    let follows_comma = s.is_punct(Some(start), b",");
    while !(s.is_any_punct(Some(end + 1), &[b")", b"&"])
        || s.kind(end + 1) == Kind::Variable
        || (follows_comma && s.is_punct(Some(end + 1), b",")))
    {
        end += 1;
    }
    for i in start..=end {
        s.clear(i);
    }
    if s.is_punct(Some(start - 1), b"(") && s.is_punct(Some(end + 1), b")") {
        for i in import..=end + 1 {
            s.clear(i);
        }
    }
}
