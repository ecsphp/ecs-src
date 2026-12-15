use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts each statement on its own line.
pub struct NoMultipleStatementsPerLine;

impl Fixer for NoMultipleStatementsPerLine {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Basic\NoMultipleStatementsPerLineFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Basic/NoMultipleStatementsPerLineFixer.php")
    }

    fn priority(&self) -> i32 {
        -1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut depth = 0;
        let mut i = 0;
        // the last token is never looked at, as in PHP-CS-Fixer
        while i + 2 < s.len() {
            let t = s.at(i);
            if t.kind == Kind::Punct {
                match t.value.as_slice() {
                    b"(" | b"[" => depth += 1,
                    b")" | b"]" => depth -= 1,
                    b"{" if s.opens_property_hooks(i, false) => i = s.match_forward(i).unwrap_or(i),
                    b";" if depth == 0 => changed |= break_line_after(s, i),
                    _ => {}
                }
            }
            i += 1;
        }
        changed
    }
}

fn break_line_after(s: &mut Stream, semicolon: usize) -> bool {
    let has_space = s.kind(semicolon + 1) == Kind::Whitespace;
    if has_space && s.at(semicolon + 1).has_newline() {
        return false;
    }
    let next = semicolon + 1 + usize::from(has_space);
    if next + 1 >= s.len() {
        return false;
    }
    let t = s.at(next);
    if t.is(Kind::Punct, b"}")
        || t.is(Kind::Punct, b";")
        || t.kind == Kind::CloseTag
        || t.is_comment()
    {
        return false;
    }
    let line_break = [b"\n", line_indent(s, semicolon)].concat();
    if has_space {
        s.set_value(semicolon + 1, line_break);
    } else {
        s.insert_at(semicolon + 1, Token::new(Kind::Whitespace, line_break));
    }
    true
}

/// IndentationTrait::getLineIndentation: the indentation after the last line
/// break before i.
pub(super) fn line_indent(s: &Stream, i: usize) -> &[u8] {
    for j in (0..i).rev() {
        let t = s.at(j);
        if !matches!(t.kind, Kind::Whitespace | Kind::InlineHtml) || belongs_to_tag(s, j) {
            continue;
        }
        if let Some(br) = t.value.iter().rposition(|c| matches!(c, b'\n' | b'\r')) {
            let line = &t.value[br + 1..];
            let end = line
                .iter()
                .take_while(|c| matches!(c, b' ' | b'\t'))
                .count();
            return &line[..end];
        }
    }
    b""
}

/// PHP lexes the whole token at j as part of the "<?php" or "?>" before it.
fn belongs_to_tag(s: &Stream, j: usize) -> bool {
    let v = s.at(j).value.as_slice();
    let is_break = matches!(v, b"\n" | b"\r" | b"\r\n");
    if v.is_empty() || j == 0 {
        return v.is_empty();
    }
    let prev = s.at(j - 1);
    match s.kind(j) {
        Kind::Whitespace => {
            prev.kind == Kind::OpenTag
                && prev.value.eq_ignore_ascii_case(b"<?php")
                && (is_break || matches!(v, b" " | b"\t"))
        }
        _ => prev.kind == Kind::CloseTag && is_break,
    }
}
