//! Conditions as Slevomat's ConditionHelper reads and negates them. Parts are
//! given by their first and last token.

use crate::stream::Stream;
use crate::token::{Kind, Token};

const LOGICAL: &[&[u8]] = &[b"and", b"or", b"xor"];
const COMPARISONS: &[(&[u8], &[u8])] = &[
    (b"==", b"!="),
    (b"!=", b"=="),
    (b"<>", b"=="),
    (b"===", b"!=="),
    (b"!==", b"==="),
    (b">=", b"<"),
    (b"<=", b">"),
    (b">", b"<="),
    (b"<", b">="),
];

/// The condition is true or false, and not only truthy. Like in Slevomat, it
/// takes a comparison or logical operator outside of brackets to tell.
pub fn is_boolean(s: &Stream, start: usize, end: usize) -> bool {
    if negated_literal(&text(s, start, end)).is_some() {
        return true;
    }
    let outer = outer_tokens(s, start, end);
    outer
        .iter()
        .any(|&i| is_logical(s, i) || is_comparison(s, i))
        && !outer.iter().any(|&i| {
            is_assignment(s.at(i))
                || s.is_any_punct(Some(i), &[b"?", b"??", b"&", b"|", b"^", b"<=>"])
                || s.is_any_keyword(
                    Some(i),
                    &[
                        b"fn",
                        b"yield",
                        b"print",
                        b"throw",
                        b"include",
                        b"include_once",
                        b"require",
                        b"require_once",
                        b"match",
                    ],
                )
        })
}

/// "true" or "false" in any case
pub fn is_boolean_literal(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Ident && negated_literal(&s.at(i).value).is_some()
}

/// The condition that is true when the given one is false.
pub fn negate(s: &Stream, start: usize, end: usize) -> Vec<u8> {
    negate_part(s, start, end, false)
}

fn negate_part(s: &Stream, start: usize, end: usize, is_nested: bool) -> Vec<u8> {
    let Some((mut first, mut last)) = trimmed(s, start, end) else {
        return text(s, start, end);
    };
    if encloses(s, first, last)
        && let Some(inner) = trimmed(s, first + 1, last - 1)
    {
        (first, last) = inner;
    }
    let mut out = text_until(s, start, first);
    out.extend(negate_trimmed(s, first, last, is_nested));
    out.extend(text_until(s, last + 1, end + 1));
    out
}

fn negate_trimmed(s: &Stream, start: usize, end: usize, is_nested: bool) -> Vec<u8> {
    let condition = text(s, start, end);
    if let Some(literal) = negated_literal(&condition) {
        return literal.to_vec();
    }
    let outer = outer_tokens(s, start, end);
    let has = |matches: &dyn Fn(usize) -> bool| outer.iter().any(|&i| matches(i));
    let has_assignment = has(&|i| is_assignment(s.at(i)));
    let wrapped = || [b"!(", condition.as_slice(), b")"].concat();

    let negation = s.is_punct(Some(start), b"!");
    if negation
        && let Some(open) = s.next_meaningful(start)
        && encloses(s, open, end)
    {
        let inside = outer_tokens(s, open + 1, end - 1);
        // without parentheses the next operator would belong to the inner one
        let is_loose = inside.iter().any(|&i| {
            is_logical(s, i) || is_assignment(s.at(i)) || s.is_any_punct(Some(i), &[b"?", b"??"])
        });
        return match is_nested && is_loose {
            true => text(s, open, end),
            false => text(s, open + 1, end - 1),
        };
    }

    let operators: Vec<usize> = outer
        .iter()
        .copied()
        .filter(|&i| is_logical(s, i))
        .collect();
    if let Some(&operator) = operators.first() {
        let operator = s.at(operator).value.to_ascii_lowercase();
        let negated: &[u8] = match operator.as_slice() {
            b"&&" => b"||",
            b"||" => b"&&",
            b"and" => b"or",
            b"or" => b"and",
            _ => return wrapped(),
        };
        let is_mixed = |&i: &usize| !s.at(i).value.eq_ignore_ascii_case(&operator);
        if operators.iter().any(is_mixed) {
            return wrapped();
        }
        let mut out = Vec::new();
        let mut from = start;
        for &i in &operators {
            out.extend(negate_part(s, from, i - 1, true));
            out.extend_from_slice(negated);
            from = i + 1;
        }
        out.extend(negate_part(s, from, end, true));
        return out;
    }

    let comparisons: Vec<usize> = outer
        .iter()
        .copied()
        .filter(|&i| is_comparison(s, i))
        .collect();
    if negation {
        let binds_looser =
            !comparisons.is_empty() || has_assignment || has(&|i| is_arithmetic(s, i));
        if binds_looser || has(&|i| s.is_any_punct(Some(i), &[b"&", b"??", b"?"])) {
            return wrapped();
        }
        let operand = s.next_non_whitespace(start).unwrap_or(end);
        return text(s, operand, end);
    }
    let needs_parentheses = (start..=end).any(|i| {
        s.is_keyword(Some(i), b"instanceof") || s.is_any_punct(Some(i), &[b"&", b"??", b"?"])
    });
    if needs_parentheses || comparisons.len() > 1 || (has_assignment && !comparisons.is_empty()) {
        return wrapped();
    }
    if let Some(&i) = comparisons.first() {
        let mut out = text_until(s, start, i);
        out.extend_from_slice(negated_comparison(s.at(i)).unwrap_or_default());
        out.extend(text(s, i + 1, end));
        return out;
    }
    if !has_assignment && has(&|i| is_arithmetic(s, i)) {
        return wrapped();
    }
    [b"!", condition.as_slice()].concat()
}

fn negated_literal(v: &[u8]) -> Option<&'static [u8]> {
    let v = v.trim_ascii();
    if v.eq_ignore_ascii_case(b"true") {
        Some(b"false")
    } else if v.eq_ignore_ascii_case(b"false") {
        Some(b"true")
    } else {
        None
    }
}

/// The parentheses at open and close belong together and are no cast.
fn encloses(s: &Stream, open: usize, close: usize) -> bool {
    s.is_punct(Some(open), b"(") && !s.is_cast_paren(open) && s.match_forward(open) == Some(close)
}

fn trimmed(s: &Stream, start: usize, end: usize) -> Option<(usize, usize)> {
    let first = (start..=end).find(|&i| !s.at(i).is_trivia())?;
    let last = (start..=end).rev().find(|&i| !s.at(i).is_trivia())?;
    Some((first, last))
}

/// The tokens in the range that stand in no brackets there.
fn outer_tokens(s: &Stream, start: usize, end: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut i = start;
    while i <= end {
        if s.is_any_punct(Some(i), &[b"(", b"[", b"{"])
            && let Some(close) = s.match_forward(i)
        {
            i = close;
        } else {
            out.push(i);
        }
        i += 1;
    }
    out
}

fn text(s: &Stream, start: usize, end: usize) -> Vec<u8> {
    text_until(s, start, end + 1)
}

fn text_until(s: &Stream, start: usize, end: usize) -> Vec<u8> {
    let tokens = s.tokens()[start..end.max(start)].iter();
    tokens.flat_map(|t| t.value.iter().copied()).collect()
}

fn is_logical(s: &Stream, i: usize) -> bool {
    s.is_any_punct(Some(i), &[b"&&", b"||"]) || s.is_any_keyword(Some(i), LOGICAL)
}

fn is_comparison(s: &Stream, i: usize) -> bool {
    negated_comparison(s.at(i)).is_some()
}

fn negated_comparison(t: &Token) -> Option<&'static [u8]> {
    let pair = COMPARISONS
        .iter()
        .find(|(operator, _)| t.is(Kind::Punct, operator))?;
    Some(pair.1)
}

fn is_arithmetic(s: &Stream, i: usize) -> bool {
    const OPERATORS: &[&[u8]] = &[
        b"+", b"-", b"*", b"/", b"%", b".", b"**", b"<<", b">>", b"|", b"^", b"<=>",
    ];
    s.is_any_punct(Some(i), OPERATORS)
}

pub fn is_assignment(t: &Token) -> bool {
    const OPERATORS: &[&[u8]] = &[
        b"=", b"+=", b"-=", b"*=", b"/=", b"%=", b".=", b"**=", b"&=", b"|=", b"^=", b"<<=",
        b">>=", b"??=",
    ];
    t.kind == Kind::Punct && OPERATORS.contains(&t.value.as_slice())
}
