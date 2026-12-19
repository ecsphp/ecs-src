use crate::calls::relex;
use crate::conditions::{is_assignment, is_boolean, is_boolean_literal, negate};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::ternary::ternaries;
use crate::token::{Kind, Token};

/// "$a > 1 ? true : false" -> "$a > 1", and "$a > 1 ? false : true" -> "$a <= 1".
pub struct UselessTernaryOperator;

impl Fixer for UselessTernaryOperator {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\UselessTernaryOperatorSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/UselessTernaryOperatorSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !(0..s.len()).any(|i| s.is_punct(Some(i), b"?")) {
            return false;
        }
        let mut useless = Vec::new();
        for (question, colon) in ternaries(s) {
            useless.extend(only_condition(s, question, colon));
        }
        useless.sort_by_key(|ternary| std::cmp::Reverse(ternary.start));
        let changed = !useless.is_empty();
        for ternary in useless {
            let condition = Token::new(Kind::Unknown, ternary.condition);
            s.replace_range(ternary.start, ternary.end, vec![condition]);
        }
        if changed {
            relex(s);
        }
        changed
    }
}

struct Ternary {
    start: usize,
    end: usize,
    /// What is left of it.
    condition: Vec<u8>,
}

fn only_condition(s: &Stream, question: usize, colon: usize) -> Option<Ternary> {
    let is_true = |value: usize| s.at(value).value.eq_ignore_ascii_case(b"true");
    let then = s.next_meaningful(question)?;
    let end = s.next_meaningful(colon)?;
    let next = s.next_meaningful(end);
    let ends_there = next.is_none_or(|n| {
        s.kind(n) == Kind::CloseTag
            || s.is_any_punct(next, &[b")", b"]", b"}", b",", b";", b":", b"=>"])
    });
    if !is_boolean_literal(s, then)
        || !is_boolean_literal(s, end)
        || s.next_meaningful(then) != Some(colon)
        || is_true(then) == is_true(end)
        || !ends_there
        || s.has_comment(question, end)
    {
        return None;
    }
    let start = condition_start(s, question)?;
    let last = s.prev_meaningful(question)?;
    if !is_boolean(s, start, last) {
        return None;
    }
    let condition = match is_true(then) {
        true => s.tokens()[start..=last]
            .iter()
            .flat_map(|t| t.value.iter().copied())
            .collect(),
        false => negate(s, start, last),
    };
    let has_space = next.is_some_and(|n| n == end + 2);
    let end = end + usize::from(has_space);
    Some(Ternary {
        start,
        end,
        condition,
    })
}

fn condition_start(s: &Stream, question: usize) -> Option<usize> {
    const WORDS: &[&[u8]] = &[
        b"return",
        b"echo",
        b"print",
        b"throw",
        b"case",
        b"yield",
        b"yield from",
        b"and",
        b"or",
        b"xor",
    ];
    let mut start = question;
    while let Some(p) = s.prev_meaningful(start) {
        let at = Some(p);
        if s.is_any_punct(at, &[b")", b"]", b"}"]) {
            start = s.match_backward(p)?;
            continue;
        }
        if s.kind(p) == Kind::OpenTag
            || is_assignment(s.at(p))
            || s.is_any_keyword(at, WORDS)
            || s.is_any_punct(at, &[b"(", b"[", b"{", b",", b";", b"=>", b"?", b":"])
        {
            break;
        }
        start = p;
    }
    Some(start).filter(|&start| start < question)
}
