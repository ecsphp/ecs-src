//! Bodies of control structures and the lines that statements take.

use crate::stream::Stream;
use crate::token::Kind;

/// Runs a rule on the source split anew, as other rules leave whitespace in
/// several tokens. They stay as they were when the rule changes nothing.
pub fn with_joined_space(s: &mut Stream, fix: impl FnOnce(&mut Stream) -> bool) -> bool {
    let is_split = s
        .tokens()
        .windows(2)
        .any(|pair| pair.iter().all(|t| t.kind == Kind::Whitespace));
    if !is_split {
        return fix(s);
    }
    let mut joined = Stream::from_source(&s.render());
    joined.set_indent(s.indent());
    let changed = fix(&mut joined);
    if changed {
        *s = joined;
    }
    changed
}

pub fn line_breaks(v: &[u8]) -> usize {
    v.iter().filter(|&&c| c == b'\n').count()
}

/// Line breaks between the end of the token at from and the start of the one at to.
pub fn breaks_between(s: &Stream, from: usize, to: usize) -> usize {
    s.tokens()[(from + 1).min(to)..to]
        .iter()
        .map(|t| line_breaks(&t.value))
        .sum()
}

/// What stands in the line of the token at i before it.
pub fn line_start(s: &Stream, i: usize) -> Vec<u8> {
    let mut parts = Vec::new();
    for t in s.tokens()[..i].iter().rev() {
        if let Some(at) = t.value.iter().rposition(|&c| c == b'\n') {
            parts.push(&t.value[at + 1..]);
            break;
        }
        parts.push(t.value.as_slice());
    }
    parts.reverse();
    parts.concat()
}

/// Slevomat's convertSpacesToTabs(): each 4 spaces at the start of a line.
pub fn spaces_to_tabs(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    for line in v.split_inclusive(|&c| c == b'\n') {
        let spaces = line.iter().take_while(|&&c| c == b' ').count();
        out.resize(out.len() + spaces / 4, b'\t');
        out.extend_from_slice(&line[spaces / 4 * 4..]);
    }
    out
}

/// The parentheses right after the keyword at i.
pub fn condition(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let open = s
        .next_meaningful(i)
        .filter(|&n| s.is_punct(Some(n), b"("))?;
    Some((open, s.match_forward(open)?))
}

/// The braces of the control structure at i.
pub fn braces(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let before = condition(s, i).map_or(i, |(_, close)| close);
    let open = s
        .next_meaningful(before)
        .filter(|&n| s.is_punct(Some(n), b"{"))?;
    Some((open, s.match_forward(open)?))
}

/// The "}" or keyword like "endwhile" that ends the loop or switch at i.
pub fn body_end(s: &Stream, i: usize) -> Option<usize> {
    if let Some((_, close)) = braces(s, i) {
        return Some(close);
    }
    let is_alternative = |i: usize| {
        condition(s, i).is_some_and(|(_, close)| s.is_punct(s.next_meaningful(close), b":"))
    };
    if !is_alternative(i) {
        return None;
    }
    let word = s.at(i).value.as_slice();
    let end = [b"end", word].concat();
    let mut depth = 0;
    for j in i..s.len() {
        if s.is_keyword(Some(j), word) && is_alternative(j) {
            depth += 1;
        } else if s.is_keyword(Some(j), &end) {
            depth -= 1;
            if depth == 0 {
                return Some(j);
            }
        }
    }
    None
}

/// The ";" that ends the statement the token at i starts.
pub fn semicolon(s: &Stream, i: usize) -> Option<usize> {
    let mut j = i;
    while j + 1 < s.len() {
        j += 1;
        if s.is_punct(Some(j), b";") {
            return Some(j);
        }
        if s.is_any_punct(Some(j), &[b"(", b"[", b"{"]) {
            j = s.match_forward(j)?;
        } else if s.is_any_punct(Some(j), &[b")", b"]", b"}"]) || s.kind(j) == Kind::CloseTag {
            return None;
        }
    }
    None
}

/// Last token of the variable, property, constant or offset that starts at i,
/// like Slevomat's IdentificatorHelper. None for others and for calls.
pub fn identifier_end(s: &Stream, i: usize) -> Option<usize> {
    let is_member = |j| s.is_any_punct(j, &[b"->", b"?->", b"::"]);
    let mut end = i;
    if s.kind(i) == Kind::Ident || s.is_punct(Some(i), b"\\") || s.is_keyword(Some(i), b"static") {
        while s
            .tokens()
            .get(end + 1)
            .is_some_and(|t| t.kind == Kind::Ident || t.is(Kind::Punct, b"\\"))
        {
            end += 1;
        }
        s.next_meaningful(end)
            .filter(|&n| s.is_punct(Some(n), b"::"))?;
    } else if s.at(i).value == b"$" {
        end = s.next_meaningful(i)?;
    } else if s.kind(i) != Kind::Variable {
        return None;
    }
    loop {
        let Some(next) = s.next_meaningful(end) else {
            return Some(end);
        };
        if is_member(Some(next)) {
            let mut part = s.next_meaningful(next)?;
            if s.at(part).value == b"$" {
                part = s.next_meaningful(part)?;
            }
            end = match s.is_punct(Some(part), b"{") {
                true => s.match_forward(part)?,
                false => part,
            };
        } else if s.is_punct(Some(next), b"[") {
            end = s.match_forward(next)?;
        } else {
            return Some(end);
        }
    }
}

/// The end of the block that opens at i, like Tokens::findBlockEnd(). None when
/// no block opens there.
pub fn block_end(s: &Stream, i: usize) -> Option<usize> {
    s.match_forward(i).or_else(|| s.attribute_end(i))
}

/// The "?" at i belongs to a ternary, not to a nullable return type.
pub fn is_ternary_mark(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"?")
        && !s
            .prev_meaningful(i)
            .is_some_and(|p| s.is_punct(Some(p), b":") && s.is_return_type_colon(p))
}
