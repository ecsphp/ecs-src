use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Groups the digits of long numbers: "1000000" -> "1_000_000", or removes the
/// separators with the strategy "no_separator".
#[derive(Clone, Copy, Default)]
pub struct NumericLiteralSeparator {
    pub no_separator: bool,
    /// Groups the digits of a number with separators again.
    pub override_existing: bool,
}

impl Fixer for NumericLiteralSeparator {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Basic\NumericLiteralSeparatorFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Basic/NumericLiteralSeparatorFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(strategy) = options.get("strategy").and_then(Value::as_str) {
            f.no_separator = strategy == "no_separator";
        }
        if let Some(v) = options.get("override_existing").and_then(Value::as_bool) {
            f.override_existing = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::Number || is_simple_offset(s, i) {
                continue;
            }
            let plain = || {
                s.at(i)
                    .value
                    .iter()
                    .copied()
                    .filter(|&c| c != b'_')
                    .collect()
            };
            let v: Vec<u8> = if self.no_separator {
                plain()
            } else if self.override_existing {
                separated(&plain())
            } else {
                separated(&s.at(i).value)
            };
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// The number at i is the offset in "$a[1000]" inside a string, where PHP allows
/// no separator. An offset in "{$a[1000]}" may have one.
fn is_simple_offset(s: &Stream, i: usize) -> bool {
    if i < 3 || !s.is_punct(Some(i - 1), b"[") || s.kind(i - 2) != Kind::Variable {
        return false;
    }
    let before = s.at(i - 3);
    match before.kind {
        Kind::String => !before.value.ends_with(b"{") || before.value.ends_with(b"\\{"),
        // "$b$a[1000]" and "$b[0]$a[1000]"
        Kind::Variable => before.value != b"$",
        _ => before.is(Kind::Punct, b"]"),
    }
}

fn separated(v: &[u8]) -> Vec<u8> {
    if v.contains(&b'_') {
        return v.to_vec();
    }
    let is_float = v.iter().any(|c| matches!(c, b'.' | b'e' | b'E'));
    match v {
        [b'0', b'b' | b'B', ..] => return group_from_right(v, 8, 2),
        [b'0', b'x' | b'X', ..] => return group_from_right(v, 2, 2),
        [b'0', b'o' | b'O', ..] => return group_from_right(v, 3, 2),
        [b'0', _, ..] if !is_float => return group_from_right(v, 3, 1),
        _ => {}
    }
    let exponent_at = v
        .iter()
        .position(|c| matches!(c, b'e' | b'E'))
        .unwrap_or(v.len());
    let (number, exponent) = v.split_at(exponent_at);
    let dot = number
        .iter()
        .position(|&c| c == b'.')
        .unwrap_or(number.len());
    let (whole, fraction) = number.split_at(dot);
    let mut out = group_from_right(whole, 3, 0);
    if let Some((dot, digits)) = fraction.split_first() {
        out.push(*dot);
        out.extend(digits.chunks(3).collect::<Vec<_>>().join(&b'_'));
    }
    let prefix = 1 + usize::from(matches!(exponent.get(1), Some(b'+' | b'-')));
    out.extend(group_from_right(exponent, 3, prefix));
    out
}

/// Puts "_" between groups of size digits; the first prefix bytes are no digits.
fn group_from_right(v: &[u8], size: usize, prefix: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len() * 2);
    for (i, &c) in v.iter().enumerate() {
        if i > prefix && (v.len() - i).is_multiple_of(size) {
            out.push(b'_');
        }
        out.push(c);
    }
    out
}
