use super::ternary_to_null_coalescing::binds_tighter;
use crate::calls::{block_end, is_name, relex};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Uses "??" instead of a ternary: "$a !== null ? $a : $b" -> "$a ?? $b".
pub struct RequireNullCoalesceOperator;

impl Fixer for RequireNullCoalesceOperator {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceOperatorSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/RequireNullCoalesceOperatorSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        while code_tokens(s).into_iter().any(|i| coalesce(s, i)) {
            relex(s);
            changed = true;
        }
        changed
    }
}

fn coalesce(s: &mut Stream, i: usize) -> bool {
    if s.is_keyword(Some(i), b"isset") {
        coalesce_isset(s, i).is_some()
    } else {
        s.is_any_punct(Some(i), &[b"===", b"!=="]) && coalesce_comparison(s, i).is_some()
    }
}

/// "isset($a) ? $a : $b"
fn coalesce_isset(s: &mut Stream, isset: usize) -> Option<()> {
    let prev = s.prev_meaningful(isset);
    let cast = prev
        .filter(|_| s.is_punct(prev, b")"))
        .and_then(|close| s.match_backward(close))
        .filter(|&open| s.is_cast_paren(open));
    let start = cast.unwrap_or(isset);
    if !starts_expression(s, start) {
        return None;
    }
    let open = s
        .next_meaningful(isset)
        .filter(|&n| s.is_punct(Some(n), b"("))?;
    let close = s.match_forward(open)?;
    let (then, colon) = ternary(s, close)?;
    let variable = significant(s, open + 1, close);
    let has_comma = variable.iter().any(|t| t.is(Kind::Punct, b","));
    if has_comma || variable != significant(s, then + 1, colon) {
        return None;
    }
    let mut text = Vec::new();
    for t in variable {
        if text.last().is_some_and(|&c| is_word(c))
            && t.value.first().is_some_and(|&c| c == b'$' || is_word(c))
        {
            text.push(b' ');
        }
        text.extend_from_slice(&t.value);
    }
    replace(s, start, colon, text);
    Some(())
}

/// "$a !== null ? $a : $b", "$a === null ? $b : $a" and "null === $a ? $b : $a"
fn coalesce_comparison(s: &mut Stream, operator: usize) -> Option<()> {
    let before = s.prev_meaningful(operator)?;
    let after = s.next_meaningful(operator)?;
    let is_yoda = is_null(s, before);
    if !is_yoda && !is_null(s, after) {
        return None;
    }
    let end = if is_yoda { after } else { before };
    let mut name = end;
    while s.is_punct(Some(name), b")") {
        name = s.prev_meaningful(s.match_backward(name)?)?;
    }
    let variable = chain_start(s, name)?;
    let start = if is_yoda { before } else { variable };
    if !starts_expression(s, start) {
        return None;
    }
    let (then, colon) = ternary(s, after)?;
    let checked = significant(s, variable, end + 1);
    let text = s.tokens()[variable..=end]
        .iter()
        .flat_map(|t| t.value.to_vec())
        .collect();
    if s.is_punct(Some(operator), b"!==") {
        if checked != significant(s, then + 1, colon) {
            return None;
        }
        replace(s, start, colon, text);
        return Some(());
    }
    let value_end = s.prev_meaningful(colon).filter(|&end| end > then)?;
    let last = end_of(s, colon, &checked)?;
    let ends = s.is_any_punct(s.next_meaningful(last), &[b")", b"]", b",", b";", b"=>"]);
    if !ends || !is_nullable_question(s, then) || binds_weaker(s, then + 1, value_end) {
        return None;
    }
    for j in value_end + 1..=last {
        s.clear(j);
    }
    replace(s, start, then, text);
    Some(())
}

fn replace(s: &mut Stream, start: usize, end: usize, mut variable: Vec<u8>) {
    variable.extend_from_slice(b" ??");
    s.replace_range(start, end, vec![Token::new(Kind::Unknown, variable)]);
}

/// The "?" right after i and its ":".
fn ternary(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let then = s
        .next_meaningful(i)
        .filter(|&n| s.is_punct(Some(n), b"?"))?;
    let mut nested = 0;
    let mut j = then + 1;
    while j < s.len() && !s.is_any_punct(Some(j), &[b")", b"]", b"}", b";"]) {
        if s.is_punct(Some(j), b"?") {
            nested += 1;
        } else if s.is_punct(Some(j), b":") && !s.is_return_type_colon(j) {
            if nested == 0 {
                return Some((then, j));
            }
            nested -= 1;
        }
        j = block_end(s, j).unwrap_or(j) + 1;
    }
    None
}

/// PHP_CodeSniffer takes "? FOO ." for a nullable type.
fn is_nullable_question(s: &Stream, then: usize) -> bool {
    let mut names = 0;
    let mut next = s.next_meaningful(then);
    while let Some(n) = next.filter(|&n| {
        is_name(s, n)
            || s.is_any_keyword(Some(n), &[b"array", b"namespace"])
            || s.is_punct(Some(n), b"\\")
    }) {
        names += 1;
        next = s.next_meaningful(n);
    }
    if names == 0 {
        !s.is_keyword(next, b"callable")
    } else {
        s.is_any_punct(next, &[b"::", b"(", b":"])
    }
}

/// No operator before start takes the condition first, as in "1 + $a === null ? 2 : $a".
fn starts_expression(s: &Stream, start: usize) -> bool {
    let Some(p) = s.prev_meaningful(start) else {
        return true;
    };
    let is_cast = || {
        s.is_punct(Some(p), b")")
            && s.match_backward(p)
                .is_some_and(|open| s.is_cast_paren(open))
    };
    let is_operator = s.is_any_punct(Some(p), &[b"<", b">", b"|>", b"@", b"->", b"?->", b"::"])
        || (binds_tighter(s.at(p)) && !s.is_punct(Some(p), b":"))
        || s.is_any_keyword(
            Some(p),
            &[b"and", b"or", b"xor", b"new", b"clone", b"instanceof"],
        );
    !is_operator && !is_cast()
}

/// An operator between from and to takes less than "??" would give it.
fn binds_weaker(s: &Stream, from: usize, to: usize) -> bool {
    let mut i = from;
    while i <= to {
        if s.is_punct(Some(i), b"?") || s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"]) {
            return true;
        }
        i = block_end(s, i).unwrap_or(i) + 1;
    }
    false
}

fn is_null(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Ident
        && s.at(i).value.eq_ignore_ascii_case(b"null")
        && !s.is_any_punct(s.prev_meaningful(i), &[b"->", b"?->", b"::", b"\\"])
}

fn is_word(c: u8) -> bool {
    c == b'_' || c >= 0x80 || c.is_ascii_alphanumeric()
}

/// The tokens of from..to without spaces and comments.
pub(super) fn significant(s: &Stream, from: usize, to: usize) -> Vec<Token> {
    s.tokens()[from..to]
        .iter()
        .filter(|t| !t.is_trivia())
        .map(|t| Token {
            pos: 0,
            ..t.clone()
        })
        .collect()
}

/// The last of the tokens, when they follow i.
pub(super) fn end_of(s: &Stream, i: usize, tokens: &[Token]) -> Option<usize> {
    tokens.iter().try_fold(i, |last, t| {
        s.next_meaningful(last)
            .filter(|&n| s.at(n).is(t.kind, &t.value))
    })
}

/// The start of the variable, property or constant that ends at end: "$a->b['c']".
pub(super) fn chain_start(s: &Stream, end: usize) -> Option<usize> {
    let mut i = end;
    loop {
        if s.is_punct(Some(i), b"]") {
            i = s
                .match_backward(i)
                .filter(|&open| s.is_offset_open(open) || s.is_punct(s.prev_meaningful(open), b"}"))
                .and_then(|open| s.prev_meaningful(open))?;
            continue;
        }
        if s.is_punct(Some(i), b"}") {
            i = s.match_backward(i)?;
        } else if s.kind(i) == Kind::Ident {
            while i > 0 && (is_separator(s, i - 1) || (is_separator(s, i) && is_part(s, i - 1))) {
                i -= 1;
            }
        } else if s.kind(i) != Kind::Variable && !s.is_keyword(Some(i), b"static") {
            return None;
        }
        let mut prev = s.prev_meaningful(i);
        // "$a->$$b"
        let dollar = prev.filter(|&p| s.at(p).is(Kind::Variable, b"$"));
        if let Some(dollar) = dollar {
            prev = s.prev_meaningful(dollar);
        }
        if !s.is_any_punct(prev, &[b"->", b"?->", b"::"]) {
            return (dollar.is_none() && !s.is_punct(Some(i), b"{")).then_some(i);
        }
        i = s.prev_meaningful(prev?)?;
    }
}

fn is_separator(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"\\")
}

fn is_part(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Ident || s.is_keyword(Some(i), b"namespace")
}
