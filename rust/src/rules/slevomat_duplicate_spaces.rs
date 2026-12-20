use crate::calls::relex;
use crate::doc_comments::is_doc;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::{TAB_WIDTH, char_count, column, expand_tabs, is_annotation};
use crate::stream::Stream;
use crate::token::Kind;

/// Leaves one space of several in a row, but for indentation.
pub struct DuplicateSpaces;

impl Fixer for DuplicateSpaces {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Whitespaces\DuplicateSpacesSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Whitespaces/DuplicateSpacesSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let fixed = match s.kind(i) {
                Kind::Whitespace => squeezed_space(s, i),
                _ if is_doc(s.at(i)) => Some(squeezed_doc(&s.at(i).value, column(s, i))),
                _ => None,
            };
            if let Some(fixed) = fixed.filter(|fixed| *fixed != s.at(i).value) {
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

/// The whitespace up to its first line break, with one space.
fn squeezed_space(s: &Stream, i: usize) -> Option<Vec<u8>> {
    let before = s.at(i.checked_sub(1)?);
    if before.value.ends_with(b"\n") {
        return None;
    }
    let v = &s.at(i).value;
    let column = column(s, i);
    let end = blanks(v);
    let width = expand_tabs(&v[..end], column).1 - column;
    (width > 1).then(|| [b" ", &v[end..]].concat())
}

fn squeezed_doc(doc: &[u8], mut column: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(doc.len());
    for (n, line) in doc.split_inclusive(|&c| c == b'\n').enumerate() {
        let mut start = match n {
            0 => 3,
            _ => line
                .iter()
                .take_while(|c| matches!(c, b' ' | b'\t'))
                .count(),
        };
        if n > 0 && line.get(start) == Some(&b'*') {
            start += 1;
            let blanks = blanks(&line[start..]);
            let is_text = !matches!(line.get(start + blanks), None | Some(b'@' | b'\r' | b'\n'));
            if is_text {
                start += blanks;
            }
        }
        let start = start.min(line.len());
        out.extend_from_slice(&line[..start]);
        column = expand_tabs(&line[..start], column).1;
        if is_annotation(&line[start..]) {
            out.extend_from_slice(&line[start..]);
        } else {
            squeeze(&line[start..], column, &mut out);
        }
        column = 0;
    }
    out
}

fn blanks(v: &[u8]) -> usize {
    v.iter().take_while(|c| matches!(c, b' ' | b'\t')).count()
}

fn squeeze(v: &[u8], mut column: usize, out: &mut Vec<u8>) {
    let mut rest = v;
    while !rest.is_empty() {
        let blanks = blanks(rest);
        let width = expand_tabs(&rest[..blanks], column).1 - column;
        if width > 1 {
            out.push(b' ');
        } else {
            out.extend_from_slice(&rest[..blanks]);
        }
        column += width;
        rest = &rest[blanks..];
        let is_blank = |c: &u8| matches!(c, b' ' | b'\t');
        let text = rest.iter().position(is_blank).unwrap_or(rest.len());
        out.extend_from_slice(&rest[..text]);
        column = (column + char_count(&rest[..text])) % (TAB_WIDTH * 1024);
        rest = &rest[text..];
    }
}
