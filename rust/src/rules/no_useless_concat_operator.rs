use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Joins two strings with the same quotes: "'a' . 'b'" -> "'ab'". With
/// juggle_simple_strings a simple string in single quotes joins one in double
/// quotes.
#[derive(Clone, Copy, Default)]
pub struct NoUselessConcatOperator {
    pub juggle_simple_strings: bool,
}

impl Fixer for NoUselessConcatOperator {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\NoUselessConcatOperatorFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/NoUselessConcatOperatorFixer.php")
    }

    fn priority(&self) -> i32 {
        5
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options
            .get("juggle_simple_strings")
            .and_then(Value::as_bool)
        {
            f.juggle_simple_strings = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for dot in (0..s.len()).rev() {
            if !s.is_punct(Some(dot), b".") {
                continue;
            }
            let Some(i) = s.prev_non_whitespace(dot) else {
                continue;
            };
            if let Some((end, value)) = joined(s, i, self.juggle_simple_strings) {
                s.set_value(i, value);
                s.replace_range(i + 1, end, Vec::new());
                changed = true;
            }
        }
        changed
    }
}

/// The last token of both strings at i, and the one string for them.
fn joined(s: &Stream, i: usize, juggle: bool) -> Option<(usize, Vec<u8>)> {
    let quote = quote(s, i)?;
    let dot = s
        .next_non_whitespace(i)
        .filter(|&dot| s.is_punct(Some(dot), b"."))?;
    let next = s.next_non_whitespace(dot)?;
    let next_quote = self::quote(s, next);
    if next_quote.is_none() || s.tokens()[i..next].iter().any(is_line_break) {
        return None;
    }
    // PHP-CS-Fixer looks for line breaks in the right string too
    if s.at(next).has_newline() {
        return None;
    }
    let left = &s.at(i).value[..s.at(i).value.len() - 1];
    let right = &s.at(next).value[1..];
    if next_quote != Some(quote) {
        let single = if quote == b'\'' {
            &left[1..]
        } else {
            &right[..right.len() - 1]
        };
        let is_simple = !single
            .iter()
            .any(|c| matches!(c, b'$' | b'"' | b'\'' | b'\\'));
        let juggled = [b"\"", &left[1..], &right[..right.len() - 1], b"\""].concat();
        return (juggle && is_simple).then_some((next, juggled));
    }
    if quote == b'"' && joins_escape(left, right) {
        return None;
    }
    Some((next, [left, right].concat()))
}

fn is_line_break(t: &crate::token::Token) -> bool {
    t.kind == Kind::Whitespace && t.has_newline()
}

fn quote(s: &Stream, i: usize) -> Option<u8> {
    let t = s.at(i);
    let &quote = t.value.first().filter(|c| matches!(c, b'\'' | b'"'))?;
    let is_whole = t.is_literal() && t.value.len() > 1 && t.value.ends_with(&[quote]);
    (is_whole && !(quote == b'"' && t.value.contains(&b'$'))).then_some(quote)
}

/// In "\1" . "2" the "2" would become a part of the escape.
fn joins_escape(left: &[u8], right: &[u8]) -> bool {
    let is_octal = |c: &u8| matches!(c, b'0'..=b'7');
    let mut i = 1;
    while i + 1 < left.len() {
        if left[i] != b'\\' {
            i += 1;
            continue;
        }
        let rest = &left[i + 1..];
        let next = right[0];
        if rest.len() < 3 && rest.iter().all(is_octal) {
            return is_octal(&next);
        }
        if matches!(rest, [b'x' | b'X'] | [b'x' | b'X', _])
            && rest[1..].iter().all(u8::is_ascii_hexdigit)
        {
            return next.is_ascii_hexdigit();
        }
        if rest == b"u" {
            return next == b'{';
        }
        i += 2;
    }
    false
}
