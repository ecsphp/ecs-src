use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Joins two strings with the same quotes: "'a' . 'b'" -> "'ab'".
pub struct NoUselessConcatOperator;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            // the joined string can go on with another one
            match joined(s, i) {
                Some((end, value)) => {
                    s.set_value(i, value);
                    s.replace_range(i + 1, end, Vec::new());
                    changed = true;
                }
                None => i += 1,
            }
        }
        changed
    }
}

/// The last token of both strings at i, and the one string for them.
fn joined(s: &Stream, i: usize) -> Option<(usize, Vec<u8>)> {
    let quote = quote(s, i)?;
    let dot = s
        .next_non_whitespace(i)
        .filter(|&dot| s.is_punct(Some(dot), b"."))?;
    let next = s.next_non_whitespace(dot)?;
    if self::quote(s, next) != Some(quote) || s.tokens()[i..next].iter().any(is_line_break) {
        return None;
    }
    let left = &s.at(i).value[..s.at(i).value.len() - 1];
    let right = &s.at(next).value[1..];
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
