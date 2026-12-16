use crate::array_items::{break_items, has_key, is_array_literal, top_level};
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;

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
