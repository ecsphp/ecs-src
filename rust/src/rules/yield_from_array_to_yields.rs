use crate::calls::{block_end, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Yields the items of an array one by one: "yield from [1, 2]" -> "yield 1; yield 2".
pub struct YieldFromArrayToYields;

impl Fixer for YieldFromArrayToYields {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\YieldFromArrayToYieldsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/YieldFromArrayToYieldsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let arrays: Vec<(usize, usize, usize)> = (1..s.len())
            .filter_map(|i| yielded_array(s, i).map(|(open, close)| (i, open, close)))
            .collect();
        let mut items = Vec::new();
        for &(i, open, close) in &arrays {
            s.clear_and_merge_space(i);
            if s.is_punct(Some(open), b"(")
                && let Some(word) = s.prev_meaningful(open)
            {
                s.clear_and_merge_space(word);
            }
            s.clear_and_merge_space(open);
            s.clear_and_merge_space(close);
            items.extend(split_items(s, open, close));
        }
        for &item in items.iter().rev() {
            s.insert_slice_at(item, vec![Token::new(Kind::Keyword, b"yield"), space()]);
        }
        s.clear_empty_tokens();
        !arrays.is_empty()
    }
}

pub(super) fn is_yield_from(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    t.kind == Kind::Keyword && t.value.len() > 5 && t.value[..5].eq_ignore_ascii_case(b"yield")
}

/// The brackets of the array in the statement "yield from [...];" at i.
fn yielded_array(s: &Stream, i: usize) -> Option<(usize, usize)> {
    if !is_yield_from(s, i) {
        return None;
    }
    let prev = s.prev_meaningful(i)?;
    if !s.is_any_punct(Some(prev), &[b";", b"{", b"}"]) && s.kind(prev) != Kind::OpenTag {
        return None;
    }
    let mut open = s.next_meaningful(i)?;
    if s.is_keyword(Some(open), b"array") {
        open = s.next_meaningful(open)?;
    } else if !s.is_punct(Some(open), b"[") {
        return None;
    }
    let close = s.match_forward(open)?;
    let is_statement = s.is_punct(s.next_meaningful(close), b";");
    let is_empty = s.next_meaningful(open) == Some(close);
    // "yield ...$a" and "yield &$a" are no valid code
    let is_plain = (open + 1..close).all(|j| {
        let starts_item = s.is_any_punct(s.prev_meaningful(j), &[b"[", b"(", b",", b"=>"]);
        !is_yield_from(s, j) && !(starts_item && s.is_any_punct(Some(j), &[b"...", b"&"]))
    });
    (is_statement && !is_empty && is_plain).then_some((open, close))
}

/// Ends each item with ";" and returns where the items start.
fn split_items(s: &mut Stream, open: usize, close: usize) -> Vec<usize> {
    let Some(first) = s.next_meaningful(open) else {
        return Vec::new();
    };
    let mut items = vec![first];
    let mut i = first;
    while i < close {
        if let Some(end) = block_end(s, i) {
            i = end;
        } else if s.is_punct(Some(i), b",") {
            s.set_value(i, b";");
            match s.next_meaningful(i).filter(|&item| item < close) {
                Some(item) => items.push(item),
                None => {
                    // the ";" of the statement
                    if let Some(end) = s.next_meaningful(close) {
                        s.clear_and_merge_space(end);
                    }
                }
            }
        }
        i += 1;
    }
    items
}
