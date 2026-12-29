use super::slevomat_long_type_hints::expand_tabs;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::{column, line_end, spaces_to_tabs};
use crate::stream::Stream;

/// Quotes the label of a heredoc without variables or escape sequences.
pub struct RequireNowdoc;

impl Fixer for RequireNowdoc {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\PHP\RequireNowdocSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/PHP/RequireNowdocSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let eol = line_end(s);
        for i in 0..s.len() {
            if s.at(i).is_literal()
                && let Some(v) = to_nowdoc(s, i, eol)
                && v != s.at(i).value
            {
                s.set_value(i, v);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The text gets tabs for spaces at the start of a line, and spaces for other tabs.
/// The line of the closing label stays.
fn to_nowdoc(s: &Stream, i: usize, eol: &[u8]) -> Option<Vec<u8>> {
    let v = &s.at(i).value;
    let prefix = usize::from(matches!(v.first(), Some(b'b' | b'B')));
    let label = v[prefix..].strip_prefix(b"<<<")?.trim_ascii_start();
    if label.starts_with(b"'") {
        return None;
    }
    let is_break = |c: &u8| matches!(c, b'\r' | b'\n');
    let start = v.iter().position(is_break)?;
    let text = start
        + if v[start..].starts_with(b"\r\n") {
            2
        } else {
            1
        };
    let end = v.iter().rposition(is_break)? + 1;

    let body = unescape(&expand_tabs(&v[text..end], 0, eol))?;
    let start = quote_label(&expand_tabs(&v[..text], column(s, i), eol));
    Some([&start, &spaces_to_tabs(&body)[..], &v[end..]].concat())
}

/// Like the sniff, leaves a label behind a space or a "b" prefix.
fn quote_label(start: &[u8]) -> Vec<u8> {
    let Some(rest) = start.strip_prefix(b"<<<") else {
        return start.to_vec();
    };
    let rest = rest.strip_prefix(b"\"").unwrap_or(rest);
    let is_word = |c: &u8| *c == b'_' || c.is_ascii_alphanumeric();
    let (label, rest) = rest.split_at(rest.iter().take_while(|c| is_word(c)).count());
    if label.is_empty() {
        return start.to_vec();
    }
    let rest = rest.strip_prefix(b"\"").unwrap_or(rest);
    [b"<<<'", label, b"'", rest].concat()
}

/// None when the text has a variable or an escape sequence that a nowdoc lacks.
fn unescape(v: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        match (v[i], v.get(i + 1)) {
            (b'$', _) | (b'\\', None) => return None,
            (b'\\', Some(b'n' | b'r' | b't' | b'v' | b'e' | b'f' | b'0'..=b'7' | b'x' | b'u')) => {
                return None;
            }
            (b'\\', Some(&c)) => {
                if !matches!(c, b'\\' | b'$') {
                    out.push(b'\\');
                }
                out.push(c);
                i += 1;
            }
            (c, _) => out.push(c),
        }
        i += 1;
    }
    Some(out)
}
