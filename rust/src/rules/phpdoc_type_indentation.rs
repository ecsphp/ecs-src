use std::sync::LazyLock;

use crate::doc_types::{
    Preg, edit_doc_comments, inner_line, is_type_end, line_type_start, lines_of, opening_of,
    quote_end,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Indents the lines of a phpdoc type by their open brackets: " *  a: int," inside
/// "array{" -> " *     a: int,".
#[derive(Default)]
pub struct PhpdocTypeIndentation {}

impl Fixer for PhpdocTypeIndentation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTypeIndentationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTypeIndentationFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let indent = s.indent().as_bytes();
        edit_doc_comments(s, |doc| fix_doc(doc, indent))
    }
}

struct Bracket {
    kind: u8,
    /// Level of the line it is in.
    level: usize,
}

fn fix_doc(doc: &[u8], indent: &[u8]) -> Vec<u8> {
    let lines = lines_of(doc);
    let mut out = Vec::with_capacity(doc.len());
    let mut i = 0;
    while let Some(&line) = lines.get(i) {
        out.extend_from_slice(line);
        i += 1;
        let fixed = line_type_start(line)
            .and_then(|start| indent_type(&line[start..], &lines[i..], indent));
        if let Some((count, fixed)) = fixed {
            out.extend(fixed);
            i += count;
        }
    }
    out
}

/// The number of lines in which the type goes on, and their fixed text. None when
/// its brackets do not match or are not closed.
fn indent_type(ty: &[u8], lines: &[&[u8]], indent: &[u8]) -> Option<(usize, Vec<u8>)> {
    static CLOSING: LazyLock<Preg> = LazyLock::new(|| Preg::new(r"^(?:\h*[)>}])+"));
    let mut brackets = Vec::new();
    scan(ty, 0, &mut brackets)?;
    let mut out = Vec::new();
    let mut count = 0;
    while let Some(top) = brackets.last() {
        let mut level = top.level + 1;
        let line = lines.get(count)?;
        let inner = inner_line(line)?;
        count += 1;
        if inner.content.is_empty() {
            out.extend_from_slice(line);
            continue;
        }
        let rest = CLOSING.end(inner.content);
        let closing = inner.content[..rest].iter().filter_map(|&c| opening_of(c));
        for (n, kind) in closing.enumerate() {
            let open = brackets.pop().filter(|open| open.kind == kind)?;
            if n == 0 {
                level = open.level;
            }
        }
        scan(&inner.content[rest..], level, &mut brackets)?;
        out.extend_from_slice(inner.prefix);
        out.push(b' ');
        out.extend(indent.repeat(level));
        out.extend_from_slice(inner.content);
        out.extend_from_slice(inner.line_break);
    }
    Some((count, out))
}

/// Opens and closes the brackets of a line, None when they do not match.
fn scan(v: &[u8], level: usize, brackets: &mut Vec<Bracket>) -> Option<()> {
    let mut i = 0;
    while let Some(&c) = v.get(i) {
        match c {
            b'\'' | b'"' => i = quote_end(v, i).unwrap_or(v.len()),
            b'(' | b'<' | b'{' => brackets.push(Bracket { kind: c, level }),
            b')' | b'>' | b'}' => {
                brackets
                    .pop()
                    .filter(|open| opening_of(c) == Some(open.kind))?;
            }
            _ if brackets.is_empty() && is_type_end(v, i) => return Some(()),
            _ => {}
        }
        i += 1;
    }
    Some(())
}
