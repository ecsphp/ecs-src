use crate::array_items::opens_array;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Writes a throw statement on one line.
pub struct SingleLineThrow;

impl Fixer for SingleLineThrow {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\SingleLineThrowFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/SingleLineThrowFixer.php")
    }

    fn priority(&self) -> i32 {
        36
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.is_keyword(Some(i), b"throw")
                && let Some(end) = statement_end(s, i).and_then(|end| s.prev_meaningful(end))
            {
                changed |= join_lines(s, i, end);
            }
        }
        changed
    }
}

/// The token after the thrown expression.
fn statement_end(s: &Stream, throw: usize) -> Option<usize> {
    let mut i = s.next_meaningful(throw)?;
    loop {
        let at = Some(i);
        if s.kind(i) == Kind::AttributeStart {
            i = s.attribute_end(i)?;
        } else if s.is_any_punct(at, &[b"(", b"["]) {
            i = s.match_forward(i)?;
        } else if s.is_punct(at, b"{") {
            let before = s.prev_meaningful(i);
            let is_dynamic = s.is_any_punct(before, &[b"->", b"?->"])
                || before.is_some_and(|p| s.at(p).is(Kind::Variable, b"$"));
            if !is_dynamic {
                return at;
            }
            i = s.match_forward(i)?;
        } else if s.kind(i) == Kind::CloseTag || s.is_any_punct(at, &[b")", b"]", b"}", b",", b";"])
        {
            return at;
        }
        i = s.next_meaningful(i)?;
    }
}

fn join_lines(s: &mut Stream, start: usize, end: usize) -> bool {
    let cannot_be_block =
        |i: usize| s.at(i).is_line_comment() && s.at(i).value.windows(2).any(|part| part == b"*/");
    if (start..end).any(cannot_be_block) {
        return false;
    }
    let mut changed = false;
    for i in start..end {
        let t = s.at(i);
        if t.kind == Kind::Comment {
            if t.is_line_comment() {
                let text = t.value.strip_prefix(b"//").unwrap_or(&t.value[1..]);
                let v = [b"/*", text, b" */"].concat();
                s.set_value(i, v);
                if s.kind(i + 1) == Kind::Whitespace {
                    s.clear(i + 1);
                }
            } else if t.has_newline() {
                let v = without_line_breaks(&t.value);
                s.set_value(i, v);
            } else {
                continue;
            }
            changed = true;
        } else if t.kind == Kind::Whitespace && t.has_newline() {
            let is_filled = |j: &usize| !s.at(*j).value.is_empty();
            let before = (0..i).rev().find(is_filled);
            let after = (i + 1..s.len()).find(is_filled);
            // PHP-CS-Fixer keeps a space in the brackets of an array
            let is_offset = |at: Option<usize>| {
                let open = at.and_then(|i| match s.at(i).value.as_slice() {
                    b"[" => Some(i),
                    b"]" => s.match_backward(i),
                    _ => None,
                });
                open.is_some_and(|open| s.is_punct(Some(open), b"[") && !opens_array(s, open))
            };
            let is_tight = s.is_any_punct(before, &[b"(", b"::", b"->", b"?->"])
                || (s.is_punct(before, b"[") && is_offset(before))
                || ((s.is_any_punct(after, &[b"(", b"::", b")", b",", b";", b"->", b"?->"])
                    || (s.is_punct(after, b"]") && is_offset(after)))
                    && !s.is_keyword(before, b"function"));
            if is_tight {
                s.clear(i);
            } else {
                s.set_value(i, b" ");
            }
            changed = true;
        }
    }
    changed
}

fn without_line_breaks(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    for (i, &c) in v.iter().enumerate() {
        match c {
            b'\r' if v.get(i + 1) == Some(&b'\n') => {}
            b'\r' | b'\n' => out.push(b' '),
            _ => out.push(c),
        }
    }
    out
}
