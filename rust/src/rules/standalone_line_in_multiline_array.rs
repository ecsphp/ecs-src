use crate::array_items::{array_opener_at, newline_items, skip_block_reversed};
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
        let mut i = 0;
        while i < s.len() {
            if let Some(start) = array_opener_at(s, i)
                && let Some(end) = s.match_forward(start)
            {
                // Symplify stops at the first array that stays as it is
                if skips(s, start, end) {
                    break;
                }
                changed |= newline_items(s, start, end, false);
            }
            i += 1;
        }
        changed
    }
}

/// Like StandaloneLineInMultilineArrayFixer::shouldSkipNestedArrayValue().
fn skips(s: &Stream, start: usize, end: usize) -> bool {
    if !is_associative(s, start, end) {
        return true;
    }
    let arrows: Vec<usize> = arrows_reversed(s, start, end).collect();
    if arrows.len() != 1 || last_value_is_array(s, arrows[0]) {
        return false;
    }
    s.prev_meaningful(start)
        .is_some_and(|before| !s.is_punct(Some(before), b"=>"))
}

/// Like ArrayWrapper::isAssociativeArray(): parentheses are not skipped.
fn is_associative(s: &Stream, start: usize, end: usize) -> bool {
    let mut i = start + 1;
    while i < end {
        if s.is_punct(Some(i), b"{") {
            i = s.match_forward(i).unwrap_or(i);
        } else if let Some(open) = array_opener_at(s, i) {
            i = s.match_forward(open).unwrap_or(i);
        }
        if s.is_punct(Some(i), b"=>") {
            return true;
        }
        i += 1;
    }
    false
}

/// The "=>" of the array, the last one first, like ArrayWrapper::getItemCount().
fn arrows_reversed(s: &Stream, start: usize, end: usize) -> impl Iterator<Item = usize> {
    let mut i = end;
    std::iter::from_fn(move || {
        while i > start {
            i -= 1;
            i = skip_block_reversed(s, i);
            if s.is_punct(Some(i), b"=>") {
                return Some(i);
            }
        }
        None
    })
}

/// Like ArrayWrapper::isFirstItemArray(), which looks at the last "=>".
fn last_value_is_array(s: &Stream, arrow: usize) -> bool {
    s.next_non_whitespace(arrow)
        .is_some_and(|value| array_opener_at(s, value).is_some())
}
