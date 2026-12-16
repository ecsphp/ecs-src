use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpdoc_parser::type_names;
use crate::stream::Stream;
use crate::token::Kind;

const TAB_WIDTH: usize = 4;

/// Writes "integer" and "boolean" in doc comments as "int" and "bool".
pub struct LongTypeHints;

impl Fixer for LongTypeHints {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\LongTypeHintsSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/LongTypeHintsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let eol = first_eol(s);
        for i in 0..s.len() {
            let v = &s.at(i).value;
            let may_have_name = |name: &[u8]| {
                v.windows(name.len())
                    .any(|part| part.eq_ignore_ascii_case(name))
            };
            if s.kind(i) != Kind::DocComment
                || !(may_have_name(b"integer") || may_have_name(b"boolean"))
            {
                continue;
            }
            let column = column(s, i);
            // PHP_CodeSniffer stops after two changes of one comment
            for _ in 0..2 {
                let Some(fixed) = shorten(&expand_tabs(&s.at(i).value, column, eol)) else {
                    break;
                };
                s.set_value(i, fixed);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// Changes the first long name. PHP_CodeSniffer indents what it wrote with tabs.
fn shorten(doc: &[u8]) -> Option<Vec<u8>> {
    let (node, short) = type_names(doc).into_iter().find_map(|t| {
        let name = &doc[t.name];
        if name.eq_ignore_ascii_case(b"integer") {
            Some((t.node, &b"int"[..]))
        } else if name.eq_ignore_ascii_case(b"boolean") {
            Some((t.node, &b"bool"[..]))
        } else {
            None
        }
    })?;
    let fixed = [&doc[..node.start], short, &doc[node.end..]].concat();
    Some(indent_with_tabs(&fixed))
}

fn indent_with_tabs(doc: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(doc.len());
    for line in doc.split_inclusive(|&c| c == b'\n') {
        let spaces = line.iter().take_while(|&&c| c == b' ').count();
        out.resize(out.len() + spaces / TAB_WIDTH, b'\t');
        out.extend_from_slice(&line[spaces - spaces % TAB_WIDTH..]);
    }
    out
}

fn first_eol(s: &Stream) -> &'static [u8] {
    let is_break = |c: &u8| matches!(c, b'\r' | b'\n');
    for t in s.tokens() {
        if let Some(p) = t.value.iter().position(is_break) {
            return match &t.value[p..] {
                [b'\n', ..] => b"\n",
                [_, b'\n', ..] => b"\r\n",
                _ => b"\r",
            };
        }
    }
    b"\n"
}

/// Number of characters before the token at i on its line.
fn column(s: &Stream, i: usize) -> usize {
    let mut line = Vec::new();
    for t in s.tokens()[..i].iter().rev() {
        if let Some(p) = t.value.iter().rposition(|&c| c == b'\n') {
            line.push(&t.value[p + 1..]);
            break;
        }
        line.push(&t.value);
    }
    line.reverse();
    let line = expand_tabs(&line.concat(), 0, b"\n");
    line.iter().filter(|&&c| !is_continuation(c)).count()
}

fn is_continuation(c: u8) -> bool {
    c & 0xc0 == 0x80
}

/// Only the line break that the file starts with ends a line.
fn expand_tabs(v: &[u8], mut column: usize, eol: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    for &c in v {
        if c == b'\t' {
            let width = TAB_WIDTH - column % TAB_WIDTH;
            out.resize(out.len() + width, b' ');
            column += width;
            continue;
        }
        out.push(c);
        if out.ends_with(eol) {
            column = 0;
        } else if !is_continuation(c) {
            column += 1;
        }
    }
    out
}
