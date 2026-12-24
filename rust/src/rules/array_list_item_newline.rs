use crate::array_items::{array_blocks, ensure_whitespace, has_line_feed, is_indexed_list};
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part};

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

    /// Like Symplify, the arrays are found once: the line breaks put in a nested
    /// array do not move the end of the array around it.
    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (start, end) in array_blocks(s) {
            if is_indexed_list(s, start, end) {
                changed |= break_after_commas(s, start, end);
            }
        }
        changed
    }
}

/// Like Symplify's ArrayItemNewliner::fixArrayOpener().
fn break_after_commas(s: &mut Stream, start: usize, end: usize) -> bool {
    let mut changed = false;
    let mut depth = 0;
    for i in (start + 1..end.min(s.len())).rev() {
        match php_content(s, i) {
            b")" | b"]" | b"}" => depth += 1,
            b"(" | b"[" | b"{" => depth -= 1,
            b"," if depth == 0 => {
                let next = i + 1;
                if next >= s.len() || has_line_feed(s, next) {
                    continue;
                }
                let ahead = (next..s.len()).find(|&k| !s.is_inline_space(k));
                if ahead.is_some_and(|k| s.kind(k) == Kind::Comment)
                    || &s.at(next).value[..] == b"{"
                {
                    continue;
                }
                changed |= ensure_whitespace(s, next, 0, b"\n");
            }
            _ => {}
        }
    }
    changed
}

/// The content PHP gives the token: the quotes of a string are tokens of their own.
fn php_content(s: &Stream, i: usize) -> &[u8] {
    let t = s.at(i);
    let v = &t.value[..];
    if t.kind != Kind::String {
        return v;
    }
    let quote = |c: Option<&u8>| matches!(c, Some(b'"' | b'`'));
    match t.part {
        Part::Head if quote(v.first()) => &v[1..],
        Part::Tail if quote(v.last()) => &v[..v.len() - 1],
        _ => v,
    }
}
