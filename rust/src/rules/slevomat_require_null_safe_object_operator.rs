use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::sniff_properties;
use crate::statements::spaces_to_tabs;
use crate::stream::Stream;
use crate::ternary::ternaries;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

/// "$a !== null ? $a->b : null" -> "$a?->b", and "$a !== null && $a->b !== null" -> "$a?->b !== null".
pub struct RequireNullSafeObjectOperator;

impl Fixer for RequireNullSafeObjectOperator {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullSafeObjectOperatorSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/RequireNullSafeObjectOperatorSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let enabled = sniff_properties::bool(options, "enable", true);
        with_options(RequireNullSafeObjectOperator, enabled, |&enabled, s| {
            enabled && RequireNullSafeObjectOperator.fix(s)
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        while let Some((start, end, code)) = (0..s.len()).find_map(|i| null_safe(s, i)) {
            let code = Token::new(Kind::Unknown, spaces_to_tabs(&code));
            s.replace_range(start, end, vec![code]);
            relex(s);
            changed = true;
        }
        changed
    }
}

type Replacement = (usize, usize, Vec<u8>);

/// What to write for the comparison with null at i and what depends on it.
fn null_safe(s: &Stream, i: usize) -> Option<Replacement> {
    let is_identical = s.is_punct(Some(i), b"===");
    if !is_identical && !s.is_punct(Some(i), b"!==") {
        return None;
    }
    let (start, (from, to), end) = compared(s, i)?;
    let after = s.next_meaningful(end)?;
    let operator: &[u8] = if is_identical { b"||" } else { b"&&" };
    if s.is_punct(Some(after), operator) {
        let next = s.next_meaningful(after)?;
        let next_end = chain_end(s, next)?;
        let member = member_after(s, (from, to), (next, next_end))?;
        let comparison = s.next_meaningful(next_end)?;
        let is_compared = s.is_punct(Some(comparison), &s.at(i).value)
            && is_null(s, s.next_meaningful(comparison));
        return is_compared.then(|| (start, next_end, joined(s, (from, to), member, next_end)));
    }
    if !s.is_punct(Some(after), b"?") || s.is_any_punct(s.prev_meaningful(start), &[b"&&", b"||"]) {
        return None;
    }
    let (_, colon) = ternaries(s)
        .into_iter()
        .find(|&(question, _)| question == after)?;
    let then = (s.next_meaningful(after)?, s.prev_meaningful(colon)?);
    let otherwise = s.next_meaningful(colon)?;
    let otherwise = (otherwise, value_end(s, otherwise)?);
    let (value, default) = match is_identical {
        true => (otherwise, then),
        false => (then, otherwise),
    };
    let is_default_null = default.0 == default.1 && is_null(s, Some(default.0));
    if chain_end(s, value.0)? != value.1 || is_identical && !is_default_null {
        return None;
    }
    let member = member_after(s, (from, to), value)?;
    let mut code = joined(s, (from, to), member, value.1);
    if !is_default_null {
        code.extend_from_slice(b" ?? ");
        code.extend(text(s, default.0, default.1));
    }
    Some((start, otherwise.1, code))
}

/// "$a === null" or "null === $a": its start, the chain, and its end.
fn compared(s: &Stream, i: usize) -> Option<(usize, (usize, usize), usize)> {
    let before = s.prev_meaningful(i)?;
    let after = s.next_meaningful(i)?;
    if is_null(s, Some(before)) {
        let end = chain_end(s, after)?;
        return Some((before, (after, end), end));
    }
    if !is_null(s, Some(after)) {
        return None;
    }
    let start = chain_start(s, before)?;
    Some((start, (start, before), after))
}

fn is_null(s: &Stream, i: Option<usize>) -> bool {
    i.is_some_and(|i| {
        s.kind(i) == Kind::Ident
            && s.at(i).value.eq_ignore_ascii_case(b"null")
            && !s.is_any_punct(s.prev_meaningful(i), &[b"->", b"?->", b"::", b"\\"])
    })
}

const MEMBER: &[&[u8]] = &[b"->", b"?->", b"::"];

fn starts_chain(s: &Stream, i: usize) -> bool {
    matches!(s.kind(i), Kind::Variable | Kind::Ident) || s.is_keyword(Some(i), b"static")
}

/// The last token of "$a->b()::$c['d']" that starts at i. Offsets and calls
/// only end a part, as Slevomat does not read further.
fn chain_end(s: &Stream, i: usize) -> Option<usize> {
    let mut end = i;
    if s.is_punct(Some(end), b"\\") {
        end = s.next_meaningful(end)?;
    }
    if !starts_chain(s, end) {
        return None;
    }
    while s.kind(end) == Kind::Ident
        && s.is_punct(Some(end + 1).filter(|&n| n < s.len()), b"\\")
        && s.kind(end + 2) == Kind::Ident
    {
        end += 2;
    }
    let mut is_call_or_member = s.kind(end) == Kind::Variable;
    loop {
        let next = s.next_meaningful(end);
        if s.is_punct(next, b"(") {
            end = s.match_forward(next?)?;
        } else if s.is_punct(next, b"[") {
            end = s.match_forward(next?)?;
            is_call_or_member = true;
            continue;
        }
        let next = s.next_meaningful(end);
        is_call_or_member |= s.is_punct(Some(end), b")");
        if !s.is_any_punct(next, MEMBER) {
            return is_call_or_member.then_some(end);
        }
        end = s
            .next_meaningful(next?)
            .filter(|&member| matches!(s.kind(member), Kind::Variable | Kind::Ident))?;
        is_call_or_member = true;
    }
}

fn chain_start(s: &Stream, end: usize) -> Option<usize> {
    let mut i = end;
    loop {
        while s.is_any_punct(Some(i), &[b")", b"]"]) {
            i = s.prev_meaningful(s.match_backward(i)?)?;
        }
        if !starts_chain(s, i) {
            return None;
        }
        let prev = s.prev_meaningful(i);
        if s.is_any_punct(prev, MEMBER) {
            i = s.prev_meaningful(prev?)?;
            continue;
        }
        while s.kind(i) == Kind::Ident && i > 0 && s.is_punct(Some(i - 1), b"\\") {
            i -= 1;
            if i > 0 && s.kind(i - 1) == Kind::Ident {
                i -= 1;
            }
        }
        let prev = s.prev_meaningful(i);
        let is_part = s.is_keyword(prev, b"new") || s.is_any_punct(prev, &[b"$", b"!", b"@", b"&"]);
        return (!is_part && chain_end(s, i) == Some(end)).then_some(i);
    }
}

/// The "->" in the second chain right after the same tokens as the first has.
fn member_after(s: &Stream, first: (usize, usize), second: (usize, usize)) -> Option<usize> {
    let code = |(from, to): (usize, usize)| (from..=to).filter(|&i| !s.at(i).is_trivia());
    let mut rest = code(second);
    for i in code(first) {
        let j = rest.next()?;
        let is_same =
            s.at(i).value == s.at(j).value || s.at(i).value == b"?->" && s.at(j).value == b"->";
        if !is_same {
            return None;
        }
    }
    rest.next().filter(|&i| s.is_punct(Some(i), b"->"))
}

/// The end of the last value of a ternary, None when it is not plain.
fn value_end(s: &Stream, start: usize) -> Option<usize> {
    let mut i = start;
    loop {
        if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
            i = s.match_forward(i)?;
        }
        let Some(next) = s.next_meaningful(i) else {
            return Some(i);
        };
        if s.is_any_punct(Some(next), &[b")", b"]", b"}", b",", b";", b"=>"]) {
            return Some(i);
        }
        if s.is_any_punct(Some(next), &[b"?", b":", b"??"]) || s.kind(next) == Kind::CloseTag {
            return None;
        }
        i = next;
    }
}

fn text(s: &Stream, from: usize, to: usize) -> Vec<u8> {
    let tokens = s.tokens()[from..=to].iter();
    tokens.flat_map(|t| t.value.iter().copied()).collect()
}

/// "$a" + "?" + "->b"
fn joined(s: &Stream, chain: (usize, usize), member: usize, end: usize) -> Vec<u8> {
    let tokens = s.tokens()[chain.0..=chain.1].iter();
    let mut out: Vec<u8> = tokens
        .filter(|t| !t.is_trivia())
        .flat_map(|t| t.value.iter().copied())
        .collect();
    out.push(b'?');
    out.extend(text(s, member, end));
    out
}
