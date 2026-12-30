use crate::array_items::ensure_whitespace;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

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
        let mut i = 1;
        // the last token is never looked at, as in PHP-CS-Fixer
        while i + 1 < s.len() {
            if s.is_keyword(Some(i), b"for") {
                i = s
                    .next_punct(i, &[b"("])
                    .and_then(|open| s.match_forward(open))
                    .unwrap_or(i);
            } else if s.is_punct(Some(i), b"{") && s.opens_property_hooks(i, false) {
                i = s.match_forward(i).unwrap_or(i);
            } else if s.is_punct(Some(i), b";") {
                changed |= break_line_after(s, i);
            }
            i += 1;
        }
        changed
    }
}

fn break_line_after(s: &mut Stream, semicolon: usize) -> bool {
    let is_line_break = |c: &u8| matches!(c, b'\n' | b'\r');
    let next = (semicolon + 1..s.len() - 1).find(|&j| {
        let t = s.at(j);
        !(t.kind == Kind::Whitespace || t.is_comment()) || t.value.iter().any(is_line_break)
    });
    let Some(next) = next.filter(|&j| {
        let t = s.at(j);
        t.kind != Kind::Whitespace && !t.is_comment()
    }) else {
        return false;
    };
    let ends_block = s.is_punct(Some(next), b"}")
        || s.kind(next) == Kind::CloseTag
        || s.is_any_keyword(
            Some(next),
            &[
                b"endif",
                b"endfor",
                b"endswitch",
                b"endwhile",
                b"endforeach",
            ],
        );
    if ends_block {
        return false;
    }
    let space = (semicolon + 1..next)
        .find(|&j| !s.at(j).is_comment())
        .unwrap_or(next);
    let line_break = [b"\n", line_indent(s, semicolon)].concat();
    ensure_whitespace(s, space, 0, &line_break)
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
