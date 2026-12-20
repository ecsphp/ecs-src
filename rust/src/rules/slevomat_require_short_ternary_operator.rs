use crate::calls::{punct, relex, space};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::statements::identifier_end;
use crate::stream::Stream;
use crate::ternary::ternaries;
use crate::token::{Kind, Token};

/// "$a ? $a : $b" -> "$a ?: $b", and "!$a ? $b : $a" -> "$a ?: $b".
pub struct RequireShortTernaryOperator;

impl Fixer for RequireShortTernaryOperator {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\ControlStructures\RequireShortTernaryOperatorSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{SLEVOMAT_SOURCE_BASE}Sniffs/ControlStructures/RequireShortTernaryOperatorSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !s.tokens().iter().any(|t| t.is(Kind::Punct, b"?")) {
            return false;
        }
        let mut found: Vec<(usize, usize, Vec<Token>)> = Vec::new();
        for (question, colon) in ternaries(s) {
            found.extend(shortened(s, question, colon));
        }
        found.sort_by_key(|edit| std::cmp::Reverse(edit.0));
        let mut changed = false;
        let mut end = usize::MAX;
        for (start, last, tokens) in found {
            if last < end {
                s.replace_range(start, last, tokens);
                end = start;
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The tokens to replace and what comes there.
fn shortened(s: &Stream, question: usize, colon: usize) -> Option<(usize, usize, Vec<Token>)> {
    let text = |from: usize, to: usize| {
        let tokens = s.tokens()[from..=to].iter();
        tokens
            .flat_map(|t| t.value.iter().copied())
            .collect::<Vec<u8>>()
    };
    let start = condition_start(s, question)?;
    let last = s.prev_meaningful(question)?;
    if start > last || s.next_meaningful(question)? == colon {
        return None;
    }
    if !s.is_punct(Some(start), b"!") {
        let is_same = text(question + 1, colon - 1).trim_ascii() == text(start, last);
        return is_same.then(|| (question + 1, colon - 1, Vec::new()));
    }
    let value = s.next_non_whitespace(colon)?;
    let end = identifier_end(s, value)?;
    let is_last = s
        .next_meaningful(end)
        .is_none_or(|n| s.is_any_punct(Some(n), &[b")", b"]", b"}", b",", b";", b"=>"]));
    if !is_last || text(value, end) != text(start + 1, last) {
        return None;
    }
    let mut tokens = s.tokens()[start + 1..question].to_vec();
    tokens.extend([punct(b"?"), punct(b":"), space()]);
    tokens.push(Token::new(
        Kind::Unknown,
        text(question + 1, colon - 1).trim_ascii(),
    ));
    Some((start, end, tokens))
}

fn condition_start(s: &Stream, question: usize) -> Option<usize> {
    let mut i = question;
    loop {
        i = i.checked_sub(1)?;
        if s.is_any_punct(Some(i), &[b")", b"]"]) {
            i = s.match_backward(i)?;
        } else if s.is_any_punct(Some(i), &[b"=", b"=>", b",", b"(", b"["])
            || s.kind(i) == Kind::OpenTag
            || s.is_any_keyword(Some(i), &[b"return", b"throw", b"case"])
        {
            return s.next_meaningful(i);
        }
    }
}
