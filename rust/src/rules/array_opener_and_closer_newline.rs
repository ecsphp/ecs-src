use crate::array_items::{
    array_blocks, ensure_whitespace, has_line_feed, is_indexed_list, opens_array_block,
};
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;

/// Puts the brackets of an array with keys on their own lines.
pub struct ArrayOpenerAndCloserNewline;

impl Fixer for ArrayOpenerAndCloserNewline {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\ArrayNotation\ArrayOpenerAndCloserNewlineFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}ArrayNotation/ArrayOpenerAndCloserNewlineFixer.php")
    }

    fn priority(&self) -> i32 {
        34
    }

    /// Like Symplify, the brackets are found once and fixed from the last one,
    /// so the end of an array can be stale when its opener is fixed.
    fn fix(&self, s: &mut Stream) -> bool {
        let mut borders: Vec<(usize, bool, usize, usize)> = Vec::new();
        for (start, end) in array_blocks(s) {
            borders.push((start, true, start, end));
            borders.push((end, false, start, end));
        }
        borders.sort_unstable_by_key(|b| std::cmp::Reverse(b.0));
        let mut changed = false;
        for (_, is_opener, start, end) in borders {
            if s.next_meaningful(start).is_none_or(|next| {
                opens_array_block(s, next) || s.is_any_punct(Some(next), &[b"]", b")"])
            }) {
                continue;
            }
            if !is_indexed_list(s, start, end) {
                continue;
            }
            let at = match is_opener {
                true => start + 1,
                false => end - 1,
            };
            // the heredoc end of PHP has no line feed, the one before it is its text's
            if at >= s.len() || has_line_feed(s, at) && (is_opener || !s.at(at).ends_heredoc()) {
                continue;
            }
            changed |= ensure_whitespace(s, at, usize::from(!is_opener), b"\n");
        }
        changed
    }
}
