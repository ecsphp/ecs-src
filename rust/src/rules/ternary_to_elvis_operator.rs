use crate::calls::block_end;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

use super::is_type_colon;

/// Drops the repeated condition: "$a ? $a : $b" -> "$a ?: $b".
pub struct TernaryToElvisOperator;

impl Fixer for TernaryToElvisOperator {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\TernaryToElvisOperatorFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/TernaryToElvisOperatorFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (2..s.len()).rev() {
            if !s.is_punct(Some(i), b"?") {
                continue;
            }
            let Some(condition) = condition(s, i) else {
                continue;
            };
            let Some((start, end)) = middle(s, i).filter(|&middle| equals(s, condition, middle))
            else {
                continue;
            };
            for j in start..=end {
                // the space in "( int )" belongs to the cast
                if s.is_cast_paren(j)
                    && let Some(close) = s.match_forward(j)
                {
                    (j + 1..=close).for_each(|k| s.clear(k));
                }
                if !s.at(j).is_trivia() {
                    s.clear_and_merge_space(j);
                }
            }
            changed = true;
        }
        changed
    }
}

/// First and last token of the condition before the "?" at i, if nothing else
/// stands between it and the start of the expression.
fn condition(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let end = s.prev_meaningful(i)?;
    let mut start = None;
    let mut next = Some(end);
    while let Some(j) = next {
        if starts_expression_after(s, j) {
            break;
        }
        let closes = s.kind(j) == Kind::AttributeEnd || s.is_any_punct(next, &[b")", b"]", b"}"]);
        let first = if closes { s.match_backward(j)? } else { j };
        // "$a++ ? $a++ : 1" counts twice
        if (first..=j).any(|j| s.is_any_punct(Some(j), &[b"++", b"--"])) {
            return None;
        }
        start = Some(first);
        next = s.prev_meaningful(first);
    }
    Some((start?, end))
}

fn starts_expression_after(s: &Stream, i: usize) -> bool {
    const ASSIGNMENTS: &[&[u8]] = &[
        b"=", b"&=", b".=", b"/=", b"-=", b"%=", b"*=", b"|=", b"+=", b"**=", b"<<=", b">>=",
        b"^=", b",", b";",
    ];
    let at = Some(i);
    if s.kind(i) == Kind::OpenTag || s.is_any_punct(at, ASSIGNMENTS) {
        return true;
    }
    if s.is_punct(at, b"[") {
        return s.is_offset_open(i);
    }
    let brace = if s.is_punct(at, b"}") {
        s.match_backward(i)
    } else {
        at
    };
    let before = brace.and_then(|brace| s.prev_meaningful(brace));
    let is_name = s.is_any_punct(before, &[b"->", b"?->", b"::"])
        || before.is_some_and(|p| s.at(p).is(Kind::Variable, b"$"));
    s.is_punct(at, b"(") || (s.is_any_punct(at, &[b"{", b"}"]) && !is_name)
}

/// First and last token between the "?" at i and its ":".
fn middle(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let start = s.next_meaningful(i)?;
    if s.is_punct(Some(start), b":") {
        return None;
    }
    let mut next = start;
    loop {
        if s.is_any_punct(Some(next), &[b")", b"]", b"}", b";"]) {
            return None;
        }
        let end = block_end(s, next).unwrap_or(next);
        next = s.next_meaningful(end)?;
        if s.is_punct(Some(next), b":") && !is_type_colon(s, next) {
            return Some((start, end));
        }
    }
}

/// Both ranges are the same code, apart from space, comments and parentheses
/// around them.
fn equals(s: &Stream, left: (usize, usize), right: (usize, usize)) -> bool {
    let tokens = |(mut start, mut end): (usize, usize)| {
        while s.is_punct(Some(start), b"(")
            && !s.is_cast_paren(start)
            && s.match_forward(start) == Some(end)
        {
            let inner = s.next_meaningful(start).zip(s.prev_meaningful(end));
            let Some(inner) = inner.filter(|(first, last)| first <= last) else {
                break;
            };
            (start, end) = inner;
        }
        let tokens = s.tokens()[start..=end].iter();
        tokens
            .filter(|t| !t.is_trivia())
            .map(|t| (t.kind, &t.value))
    };
    tokens(left).eq(tokens(right))
}
