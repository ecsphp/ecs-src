use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Indents a chained call on its own line one level deeper than the chain.
pub struct MethodChainingIndentation;

impl Fixer for MethodChainingIndentation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\MethodChainingIndentationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/MethodChainingIndentationFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 1..s.len() {
            if !s.is_any_punct(Some(i), &[b"->", b"?->"]) {
                continue;
            }
            let Some(old) = line_indent(s, i - 1).map(<[u8]>::to_vec) else {
                continue;
            };
            let new = expected_indent(s, i);
            if new == old {
                continue;
            }
            // the whole space is replaced, blank lines too
            s.set_value(i - 1, [&b"\n"[..], &new].concat());
            // the lines of the arguments move with the call
            let close = s
                .next_non_whitespace(i)
                .and_then(|name| s.next_non_whitespace(name))
                .filter(|&open| s.is_punct(Some(open), b"("))
                .and_then(|open| s.match_forward(open));
            for j in i + 1..close.unwrap_or(i) {
                replace_indent(s, j, &old, &new);
            }
            changed = true;
        }
        changed
    }
}

/// The indentation after the line break in the whitespace at i.
fn line_indent(s: &Stream, i: usize) -> Option<&[u8]> {
    let v = &s.at(i).value;
    let line_break = v.iter().rposition(|&c| c == b'\n')?;
    (s.kind(i) == Kind::Whitespace).then(|| &v[line_break + 1..])
}

/// The indentation at the end of the HTML at i, or between "<?php\n" and the code.
fn tag_indent(s: &Stream, i: usize) -> Option<&[u8]> {
    let v = s.at(i).value.as_slice();
    if s.kind(i) == Kind::Whitespace {
        return (i > 0 && s.kind(i - 1) == Kind::OpenTag && s.at(i - 1).has_newline()).then_some(v);
    }
    let line_break = v.iter().rposition(|&c| c == b'\n')?;
    let indent = &v[line_break + 1..];
    let is_blank = indent.iter().all(|c| matches!(c, b' ' | b'\t'));
    (s.kind(i) == Kind::InlineHtml && is_blank).then_some(indent)
}

fn replace_indent(s: &mut Stream, i: usize, old: &[u8], new: &[u8]) {
    let Some(rest) = line_indent(s, i).and_then(|indent| indent.strip_prefix(old)) else {
        return;
    };
    let v = &s.at(i).value;
    let line_break = v.len() - old.len() - rest.len();
    let v = [&v[..line_break], new, rest].concat();
    s.set_value(i, v);
}

/// MethodChainingIndentationFixer::getExpectedIndentAt
fn expected_indent(s: &Stream, operator: usize) -> Vec<u8> {
    let Some(end) = s.prev_meaningful(operator) else {
        return s.indent().as_bytes().to_vec();
    };
    let mut i = end;
    loop {
        if s.is_punct(Some(i), b")") {
            i = s.match_backward(i).unwrap_or(i);
        }
        if let Some(indent) = line_indent(s, i).or_else(|| tag_indent(s, i)) {
            let level: &[u8] = if needs_extra_level(s, i, end) {
                s.indent().as_bytes()
            } else {
                b""
            };
            return [indent, level].concat();
        }
        if i == 0 {
            return s.indent().as_bytes().to_vec();
        }
        i -= 1;
    }
}

/// MethodChainingIndentationFixer::currentLineRequiresExtraIndentLevel
fn needs_extra_level(s: &Stream, start: usize, end: usize) -> bool {
    let first = s.next_meaningful(start);
    if s.is_any_punct(first, &[b"->", b"?->"]) {
        return first
            .and_then(|operator| s.next_meaningful(operator))
            .and_then(|name| s.next_meaningful(name))
            .and_then(|open| {
                s.match_forward(open)
                    .filter(|_| s.is_punct(Some(open), b"("))
            })
            .is_some_and(|close| close > end);
    }
    first.is_some()
        && (!s.is_punct(Some(end), b")") || s.match_backward(end).is_some_and(|open| open >= start))
}
