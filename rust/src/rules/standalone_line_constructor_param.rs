use super::line_length::literal_ends;
use crate::array_items::opens_array;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts each constructor parameter on its own line.
pub struct StandaloneLineConstructorParam;

impl Fixer for StandaloneLineConstructorParam {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Spacing\StandaloneLineConstructorParamFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Spacing/StandaloneLineConstructorParamFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"function")
                || !s
                    .next_meaningful(i)
                    .is_some_and(|name| s.at(name).value == b"__construct")
            {
                continue;
            }
            let open = s
                .next_punct(i, &[b"(", b";"])
                .filter(|&open| s.is_punct(Some(open), b"("));
            let close = open.and_then(|open| s.match_forward(open));
            if let (Some(open), Some(close)) = (open, close)
                && s.next_meaningful(open) != Some(close)
            {
                changed |= break_parameters(s, open, close);
            }
        }
        changed
    }
}

/// TokensNewliner::breakItems
pub(super) fn break_parameters(s: &mut Stream, open: usize, close: usize) -> bool {
    let literal_ends = literal_ends(s);
    let level = indent_level(s, open);
    let item = [b"\n", s.indent().as_bytes().repeat(level + 1).as_slice()].concat();
    let end = [b"\n", s.indent().as_bytes().repeat(level).as_slice()].concat();
    let mut changed = break_before_close(s, open, close, &literal_ends, &end);
    let mut i = close;
    while i > open + 1 {
        i -= 1;
        if let Some(start) = s.attribute_start_of(i) {
            i = start;
        } else if s.is_punct(Some(i), b")") || literal_ends.get(i) == Some(&true) {
            i = s.match_backward(i).unwrap_or(i);
        }
        if s.is_punct(Some(i), b",") && !ends_item_line(s, i) {
            changed |= set_space(s, i + 1, i + 1, &item);
        }
    }
    let is_long_array =
        s.is_keyword(Some(open + 1), b"array") && s.is_punct(s.next_meaningful(open + 1), b"(");
    let starts_array = (opens_array(s, open + 1) || is_long_array) && !is_method_call(s, open);
    let insert_at = open + 1 + usize::from(starts_array);
    let at = match s.kind(open + 1) {
        Kind::Whitespace => open + 1,
        _ => open,
    };
    changed | set_space(s, at, insert_at, &item)
}

/// CallAnalyzer: "->" stands before "(", with no single space between them.
fn is_method_call(s: &Stream, open: usize) -> bool {
    (0..open)
        .rev()
        .find(|&i| s.is_punct(Some(i), b"->") || s.at(i).is(Kind::Whitespace, b" "))
        .is_some_and(|i| s.kind(i) == Kind::Punct)
}

/// IndentDetector: how many times the line the token at i is on is indented.
fn indent_level(s: &Stream, i: usize) -> usize {
    let count = |v: &[u8]| String::from_utf8_lossy(v).matches(s.indent()).count();
    for j in (1..=i).rev() {
        let v = &s.at(j).value;
        let line = v.iter().rposition(|&c| c == b'\n').map(|br| br + 1);
        // PHP lexes the line break after "<?php" and "?>" as part of them
        let is_after_tag = matches!(s.kind(j - 1), Kind::OpenTag | Kind::CloseTag)
            && line.is_some_and(|line| v[..line].trim_ascii().is_empty() && line <= 2)
            && !v.starts_with(b"\n\n");
        if is_after_tag && (s.kind(j) != Kind::Whitespace || !v.contains(&b'\t')) {
            return 0;
        }
        if let Some(line) = line {
            return count(&v[line..]);
        }
        if s.kind(j) == Kind::Whitespace && v.iter().any(|&c| c != b' ') {
            return count(v);
        }
    }
    0
}

fn break_before_close(
    s: &mut Stream,
    open: usize,
    close: usize,
    literal_ends: &[bool],
    end: &[u8],
) -> bool {
    let last = close - 1;
    let ends_filled_array = literal_ends[last]
        && s.match_backward(last)
            .is_some_and(|start| s.next_meaningful(start) != Some(last));
    // after "[1, 2]", Symplify breaks the line inside the array
    if ends_filled_array
        && !is_method_call(s, open)
        && close > open + 3
        && !literal_ends[close - 3]
        && !opens_array(s, close - 3)
        && s.kind(close - 3) != Kind::Whitespace
    {
        return set_space(s, last, last, end);
    }
    set_space(s, last, close, end)
}

/// A line break, a comment or a blank line follows the comma.
fn ends_item_line(s: &Stream, comma: usize) -> bool {
    let has_break = |i: usize| s.tokens().get(i).is_some_and(|t| t.value.contains(&b'\n'));
    has_break(comma + 1) || s.tokens().get(comma + 2).is_some_and(Token::is_comment)
}

/// Makes the token at i v when it is space, else inserts v at the index given.
fn set_space(s: &mut Stream, i: usize, insert_at: usize, v: &[u8]) -> bool {
    if s.kind(i) != Kind::Whitespace {
        s.insert_at(insert_at, Token::new(Kind::Whitespace, v));
        return true;
    }
    let differs = s.at(i).value != v;
    if differs {
        s.set_value(i, v);
    }
    differs
}
