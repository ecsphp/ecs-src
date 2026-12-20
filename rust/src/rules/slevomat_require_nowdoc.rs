use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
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
        for i in 0..s.len() {
            if s.at(i).is_literal()
                && let Some(v) = to_nowdoc(&s.at(i).value)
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

fn to_nowdoc(v: &[u8]) -> Option<Vec<u8>> {
    let rest = v.strip_prefix(b"<<<")?;
    let (start, body) = rest.split_at(rest.iter().position(|&c| c == b'\n')?);
    let label = start.strip_suffix(b"\r").unwrap_or(start);
    let line_end = &start[label.len()..];
    let label = label
        .strip_prefix(b"\"")
        .and_then(|l| l.strip_suffix(b"\""))
        .unwrap_or(label);
    if !label
        .iter()
        .all(|&c| c == b'_' || c.is_ascii_alphanumeric())
    {
        return None;
    }
    let body = unescape(body)?;
    Some([b"<<<'", label, b"'", line_end, &body].concat())
}

/// None when the text has a variable or an escape sequence that a nowdoc lacks.
fn unescape(v: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        match (v[i], v.get(i + 1)) {
            (b'$', _) | (b'\\', None | Some(b'\n')) => return None,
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
