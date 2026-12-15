use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Token, split_binary_prefix};

/// Converts a double-quoted string to single quotes when neither has to escape.
pub struct SingleQuote;

impl Fixer for SingleQuote {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\StringNotation\SingleQuoteFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}StringNotation/SingleQuoteFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if let Some(v) = single_quoted(s.at(i)) {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

fn single_quoted(t: &Token) -> Option<Vec<u8>> {
    if !t.is_literal() {
        return None;
    }
    let (prefix, v) = split_binary_prefix(&t.value);
    let content = v.strip_prefix(b"\"")?.strip_suffix(b"\"")?;
    if content.contains(&b'\'') || interpolates(content) || has_other_escape(content) {
        return None;
    }
    let mut out = [prefix, b"'"].concat();
    for (k, &c) in content.iter().enumerate() {
        if c != b'\\' || !matches!(content.get(k + 1), Some(b'"' | b'$')) {
            out.push(c);
        }
    }
    out.push(b'\'');
    Some(out)
}

/// An unescaped "$name", "${" or "{$".
fn interpolates(content: &[u8]) -> bool {
    let mut k = 0;
    while k < content.len() {
        let next = content.get(k + 1).copied();
        match content[k] {
            b'\\' => k += 1,
            b'$' if next.is_some_and(|c| {
                matches!(c, b'{' | b'_') || c >= 0x80 || c.is_ascii_alphabetic()
            }) =>
            {
                return true;
            }
            b'{' if next == Some(b'$') => return true,
            _ => {}
        }
        k += 1;
    }
    false
}

/// A backslash that escapes none of \, " and $, which single quotes would keep.
fn has_other_escape(content: &[u8]) -> bool {
    let mut k = 0;
    while k < content.len() {
        if content[k] == b'\\' {
            k += 1;
            if !matches!(content.get(k), Some(b'\\' | b'"' | b'$')) {
                return true;
            }
        }
        k += 1;
    }
    false
}
