use crate::array_items::{
    break_items, has_key, is_destructuring, opens_array, set_space_after, top_level,
};
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts each item of an array with keys on its own line.
pub struct ArrayListItemNewline;

impl Fixer for ArrayListItemNewline {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayListItemNewlineFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}ArrayNotation/ArrayListItemNewlineFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut outer_lists = Vec::new();
        let mut open = 0;
        while open < s.len() {
            let close = match opens_array(s, open) {
                true => s.match_forward(open),
                false => None,
            };
            if let Some(close) = close
                && has_key(s, open, close)
                && !is_destructuring(s, open)
            {
                if spans_lines(s, open, close) {
                    changed |= break_after_commas(s, open, close);
                } else {
                    outer_lists.extend(lists_ending_with(s, close));
                    changed |= expand(s, open, close);
                }
            }
            open += 1;
        }
        outer_lists.sort_unstable();
        for list in outer_lists.into_iter().rev() {
            changed |= set_space_after(s, list, b"\n");
        }
        changed
    }
}

fn expand(s: &mut Stream, open: usize, mut close: usize) -> bool {
    // like TrailingCommaInMultilineFixer, no comma after a heredoc
    let last = s
        .prev_meaningful(close)
        .filter(|&last| !s.is_punct(Some(last), b",") && !s.at(last).ends_heredoc());
    if let Some(last) = last {
        s.insert_at(last + 1, Token::new(Kind::Punct, b","));
        close += 1;
    }
    break_items(s, open, close) | last.is_some()
}

/// A line break is directly in the array, not in one of its items.
fn spans_lines(s: &Stream, open: usize, close: usize) -> bool {
    top_level(s, open, close).any(|i| has_line_break(s, i))
}

fn has_line_break(s: &Stream, i: usize) -> bool {
    i < s.len() && s.kind(i) == Kind::Whitespace && s.at(i).has_newline()
}

/// Lists without keys that the array closed at i is the end of. Symplify breaks
/// the line after their "[" too, once it has expanded the array.
fn lists_ending_with(s: &Stream, mut i: usize) -> Vec<usize> {
    let mut lists = Vec::new();
    loop {
        let mut next = s.next_meaningful(i);
        if s.is_punct(next, b",") {
            next = next.and_then(|comma| s.next_meaningful(comma));
        }
        let Some(close) = next.filter(|_| s.is_any_punct(next, &[b")", b"]"])) else {
            return lists;
        };
        let Some(open) = s.match_backward(close) else {
            return lists;
        };
        i = close;
        if !opens_array(s, open) || has_key(s, open, close) || is_destructuring(s, open) {
            continue;
        }
        let starts_with_array = s
            .next_meaningful(open)
            .is_some_and(|first| opens_array(s, first));
        if !starts_with_array {
            if !has_line_break(s, open + 1) {
                lists.push(open);
            }
            continue;
        }
        let has_one_item = !top_level(s, open, close)
            .any(|i| s.is_punct(Some(i), b",") && s.next_meaningful(i) != Some(close));
        if has_one_item && (open..close).any(|i| has_line_break(s, i)) {
            return lists;
        }
    }
}

/// Like in blink, the end does not move with the line breaks added before it, so
/// the last commas can stay or an array at the end can get line breaks.
fn break_after_commas(s: &mut Stream, open: usize, close: usize) -> bool {
    let mut changed = false;
    let mut i = open + 1;
    while i < close {
        if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
            i = s.match_forward(i).filter(|&end| end < close).unwrap_or(i);
        } else if s.is_punct(Some(i), b",") && !has_line_break(s, i + 1) {
            let next = s.next_non_whitespace(i).filter(|&next| next < close);
            if next.is_some_and(|next| !s.at(next).is_comment() && !s.is_punct(Some(next), b"{")) {
                changed |= set_space_after(s, i, b"\n");
            }
        }
        i += 1;
    }
    changed
}
