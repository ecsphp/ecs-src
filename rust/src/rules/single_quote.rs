use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Token, split_binary_prefix};

/// Converts a double-quoted string to single quotes when neither has to escape.
/// With strings_containing_single_quote_chars also a string with single
/// quotes, which get escaped.
#[derive(Clone, Copy, Default)]
pub struct SingleQuote {
    pub with_single_quotes: bool,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(with) = options
            .get("strings_containing_single_quote_chars")
            .and_then(Value::as_bool)
        {
            f.with_single_quotes = with;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if let Some(v) = single_quoted(s.at(i), self.with_single_quotes) {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

fn single_quoted(t: &Token, with_single_quotes: bool) -> Option<Vec<u8>> {
    if !t.is_literal() {
        return None;
    }
    let (prefix, v) = split_binary_prefix(&t.value);
    let content = v.strip_prefix(b"\"")?.strip_suffix(b"\"")?;
    if !with_single_quotes && content.contains(&b'\'')
        || interpolates(content)
        || has_other_escape(content)
    {
        return None;
    }
    let mut out = [prefix, b"'"].concat();
    let mut k = 0;
    while k < content.len() {
        match (content[k], content.get(k + 1)) {
            (b'\\', Some(&c @ (b'"' | b'$'))) => {
                out.push(c);
                k += 1;
            }
            (b'\'', _) => out.extend(b"\\'"),
            (c, _) => out.push(c),
        }
        k += 1;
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
