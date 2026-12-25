use crate::array_items::{array_blocks, ensure_whitespace, has_line_feed, is_indexed_list};
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part, Token};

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
        if s.kind(i) == Kind::String {
            depth += string_depth(s.at(i));
            continue;
        }
        match &s.at(i).value[..] {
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

/// The closers less the openers among the tokens PHP makes of a string part:
/// its quotes, the "{" and "}" around code and the text between are apart.
fn string_depth(t: &Token) -> i32 {
    let mut v = &t.value[..];
    let quote = |c: Option<&u8>| matches!(c, Some(b'"' | b'`'));
    if t.part == Part::Head && quote(v.first()) {
        v = &v[1..];
    }
    if t.part == Part::Tail && quote(v.last()) {
        v = &v[..v.len() - 1];
    }
    let mut depth = 0;
    if matches!(t.part, Part::Mid | Part::Tail) && v.first() == Some(&b'}') {
        depth += 1;
        v = &v[1..];
    }
    if matches!(t.part, Part::Head | Part::Mid) && v.ends_with(b"{") && !v.ends_with(b"${") {
        depth -= 1;
        v = &v[..v.len() - 1];
    }
    depth
        + match v {
            b")" | b"]" | b"}" => 1,
            b"(" | b"[" | b"{" => -1,
            _ => 0,
        }
}
