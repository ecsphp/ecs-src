use crate::array_items::{array_opener_at, ensure_whitespace, has_line_feed};
use crate::calls::is_constant_string;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Gives each item of a multiline array a line of its own:
/// "[$a,\n    $b]" -> "[\n    $a,\n    $b\n]".
#[derive(Default)]
pub struct FullyMultilineArray {}

impl Fixer for FullyMultilineArray {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\FullyMultilineArrayFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/FullyMultilineArrayFixer.php")
    }

    fn priority(&self) -> i32 {
        30
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            // most arrays are on one line, and telling them from destructuring is slow
            let is_multiline = |close| is_multiline(s, i, close);
            if s.is_punct(Some(i), b"[") && !s.match_forward(i).is_some_and(is_multiline) {
                continue;
            }
            if let Some(open) = array_opener_at(s, i)
                && let Some(close) = s.match_forward(open)
            {
                changed |= break_array(s, open, close).unwrap_or(false);
            }
        }
        changed
    }
}

fn break_array(s: &mut Stream, open: usize, close: usize) -> Option<bool> {
    if s.next_meaningful(open) == Some(close) || !is_multiline(s, open, close) {
        return None;
    }
    let indent = line_indent(s, open)?;
    let closing = [b"\n", indent.as_slice()].concat();
    let item = [closing.as_slice(), s.indent().as_bytes()].concat();
    let mut changed = false;
    if !is_end_of_line_comment(s, s.prev_non_whitespace(close)?) {
        changed |= ensure_space_before(s, close, &closing);
    }
    let mut i = s.prev_non_whitespace(close)?;
    while i > open {
        i = skip_block(s, i);
        if s.is_punct(Some(i), b",") {
            changed |= break_after(s, i, &item).unwrap_or(false);
        }
        i -= 1;
    }
    Some(changed | break_after(s, open, &item).unwrap_or(false))
}

/// A line break stands between the items or next to them, or one is a heredoc.
fn is_multiline(s: &Stream, open: usize, close: usize) -> bool {
    let mut i = close - 1;
    while i > open {
        if s.at(i).ends_heredoc() {
            return true;
        }
        i = skip_block(s, i);
        if s.at(i).is_trivia() && has_line_feed(s, i) {
            return true;
        }
        i -= 1;
    }
    false
}

/// The start of the block or heredoc that ends at i, else i.
fn skip_block(s: &Stream, i: usize) -> usize {
    let start = if s.at(i).ends_heredoc() {
        (0..=i).rev().find(|&j| s.at(j).starts_heredoc())
    } else {
        s.match_backward(i).or_else(|| s.attribute_start_of(i))
    };
    start.unwrap_or(i)
}

/// What the line of the token at i starts with; None when it starts in a string
/// or in HTML.
fn line_indent(s: &Stream, i: usize) -> Option<Vec<u8>> {
    for j in (0..i).rev() {
        match s.kind(j) {
            Kind::Whitespace if has_line_feed(s, j) => {
                // PHP lexes the first line break as part of "<?php"
                let space = s.space_after_tag(j);
                let line_break = space.iter().rposition(|&c| c == b'\n');
                return Some(line_break.map_or_else(Vec::new, |at| space[at + 1..].to_vec()));
            }
            Kind::InlineHtml => {
                // PHP lexes the first line break as part of "?>"
                let html = s.at(j).value.as_slice();
                let after_tag = match html.strip_prefix(b"\r").unwrap_or(html) {
                    [b'\n', rest @ ..] if j > 0 && s.kind(j - 1) == Kind::CloseTag => rest,
                    _ => html,
                };
                if after_tag.contains(&b'\n') {
                    return None;
                }
            }
            Kind::String if has_line_feed_in_text(s.at(j)) => return None,
            _ => {}
        }
    }
    Some(Vec::new())
}

/// PHP lexes a part of the string with a line break as T_ENCAPSED_AND_WHITESPACE.
fn has_line_feed_in_text(t: &Token) -> bool {
    let first = usize::from(t.starts_heredoc());
    !is_constant_string(t) && t.value.iter().filter(|&&c| c == b'\n').nth(first).is_some()
}

fn break_after(s: &mut Stream, i: usize, item: &[u8]) -> Option<bool> {
    let next = s.next_non_whitespace(i)?;
    if is_end_of_line_comment(s, next) {
        return None;
    }
    if s.at(next).is_comment() && !is_line_break(s, i + 1) {
        let after = s.next_meaningful(next)?;
        return (!is_line_break(s, after - 1)).then(|| ensure_space_before(s, after, item));
    }
    let ends_array = s.is_any_punct(s.next_meaningful(i), &[b"]", b")"]);
    (!ends_array && !is_line_break(s, i + 1)).then(|| ensure_whitespace(s, i + 1, 0, item))
}

fn ensure_space_before(s: &mut Stream, i: usize, v: &[u8]) -> bool {
    let has_space = s.kind(i - 1) == Kind::Whitespace;
    ensure_whitespace(s, i - usize::from(has_space), 0, v)
}

fn is_end_of_line_comment(s: &Stream, i: usize) -> bool {
    s.at(i).is_comment() && (s.at(i).value.ends_with(b"\n") || is_line_break(s, i + 1))
}

fn is_line_break(s: &Stream, i: usize) -> bool {
    i < s.len() && s.kind(i) == Kind::Whitespace && has_line_feed(s, i)
}
