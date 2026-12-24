use crate::array_items::{has_key, is_array_literal, line_indent, set_space_after, top_level};
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts each item of an array with keys on its own line.
pub struct StandaloneLineInMultilineArray;

impl Fixer for StandaloneLineInMultilineArray {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\ArrayNotation\StandaloneLineInMultilineArrayFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}ArrayNotation/StandaloneLineInMultilineArrayFixer.php")
    }

    fn priority(&self) -> i32 {
        5
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for open in 0.. {
            if open >= s.len() {
                break;
            }
            if !s.is_punct(Some(open), b"[") || !is_array_literal(s, open) {
                continue;
            }
            let Some(close) = s.match_forward(open) else {
                continue;
            };
            if s.next_meaningful(open) == Some(close) {
                continue;
            }
            // Symplify stops at the first array that stays as it is
            if !is_broken(s, open, close) {
                break;
            }
            changed |= break_items(s, open, close);
        }
        changed
    }
}

/// The array has keys, and more than one item unless that one holds an array.
fn is_broken(s: &Stream, open: usize, close: usize) -> bool {
    if !has_key(s, open, close) {
        return false;
    }
    let mut items = top_level(s, open, close)
        .filter(|&i| s.is_punct(Some(i), b",") && s.next_meaningful(i) != Some(close));
    let first_arrow = top_level(s, open, close).find(|&i| s.is_punct(Some(i), b"=>"));
    let holds_array = first_arrow
        .and_then(|arrow| s.next_meaningful(arrow))
        .is_some_and(|value| s.is_punct(Some(value), b"["));
    let before = s.prev_meaningful(open);
    items.next().is_some() || holds_array || before.is_none() || s.is_punct(before, b"=>")
}

/// TokensNewliner::breakItems: the closer, the commas from the last one, then
/// the opener get their line break.
fn break_items(s: &mut Stream, open: usize, close: usize) -> bool {
    let base = line_indent(s, open);
    let item = [b"\n", base.as_slice(), s.indent().as_bytes()].concat();
    let mut changed = ensure_space(s, close - 1, close, &[b"\n", base.as_slice()].concat());
    let mut i = close - 1;
    while i > open {
        i = block_start(s, i);
        if s.is_punct(Some(i), b",") && !ends_item(s, i) {
            changed |= set_space_after(s, i, &item);
        }
        i -= 1;
    }
    let at = match s.is_punct(Some(open + 1), b"[") && !is_method_call(s, open) {
        // Symplify breaks the line inside the nested array
        true => open + 2,
        false => open + 1,
    };
    changed | ensure_space(s, open + 1, at, &item)
}

/// Tokens::ensureWhitespaceAtIndex: the whitespace at i becomes v, or v goes in
/// at the given place.
fn ensure_space(s: &mut Stream, i: usize, at: usize, v: &[u8]) -> bool {
    if s.kind(i) == Kind::Whitespace {
        let differs = s.at(i).value != v;
        s.set_value(i, v.to_vec());
        return differs;
    }
    s.insert_at(at, Token::new(Kind::Whitespace, v.to_vec()));
    true
}

/// TokenSkipper::skipBlocksReversed: the start of the block that ends at i.
fn block_start(s: &Stream, i: usize) -> usize {
    if let Some(start) = s.attribute_start_of(i) {
        return start;
    }
    if s.is_any_punct(Some(i), &[b")", b"]"]) {
        return s.match_backward(i).unwrap_or(i);
    }
    i
}

/// The comma has a line break or a comment after it already.
fn ends_item(s: &Stream, comma: usize) -> bool {
    let has_break = s
        .tokens()
        .get(comma + 1)
        .is_some_and(|t| t.value.contains(&b'\n'));
    has_break || s.tokens().get(comma + 2).is_some_and(Token::is_comment)
}

/// CallAnalyzer::isMethodCall: a "->" comes before the bracket, sooner than a
/// single space.
fn is_method_call(s: &Stream, open: usize) -> bool {
    (0..open)
        .rev()
        .map(|j| s.at(j))
        .find(|t| &t.value[..] == b"->" || (t.kind == Kind::Whitespace && &t.value[..] == b" "))
        .is_some_and(|t| &t.value[..] == b"->")
}
