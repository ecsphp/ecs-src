use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part, Token, split_binary_prefix};

/// Replaces the deprecated "${name}" in strings with "{$name}".
pub struct SimpleToComplexStringVariable;

impl Fixer for SimpleToComplexStringVariable {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\StringNotation\SimpleToComplexStringVariableFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}StringNotation/SimpleToComplexStringVariableFixer.php")
    }

    fn priority(&self) -> i32 {
        -10
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if let Some(v) = with_complex_variables(s.at(i)) {
                s.set_value(i, v);
                changed = true;
            }
        }
        if changed {
            // splits the new variables into their tokens
            *s = Stream::from_source(&s.render());
        }
        changed
    }
}

fn with_complex_variables(t: &Token) -> Option<Vec<u8>> {
    let v = t.value.as_slice();
    if t.kind != Kind::String || !v.windows(2).any(|part| part == b"${") || !interpolates(t) {
        return None;
    }
    let mut out = Vec::with_capacity(v.len() + 2);
    let mut i = 0;
    let mut changed = false;
    while i < v.len() {
        if v[i] == b'\\' {
            let end = (i + 2).min(v.len());
            out.extend_from_slice(&v[i..end]);
            i = end;
            continue;
        }
        if let Some(name) = simple_variable(&v[i..]) {
            // "$${a}" would become a variable variable
            if i > 0 && v[i - 1] == b'$' && out.last() == Some(&b'$') && !ends_with_escape(&out) {
                out.insert(out.len() - 1, b'\\');
            }
            out.extend_from_slice(b"{$");
            out.extend_from_slice(name);
            i += 2 + name.len();
            changed = true;
            continue;
        }
        out.push(v[i]);
        i += 1;
    }
    changed.then_some(out)
}

/// Not a single-quoted string or a nowdoc.
fn interpolates(t: &Token) -> bool {
    let (_, v) = split_binary_prefix(&t.value);
    if t.part != Part::Whole {
        return true;
    }
    let marker = v.strip_prefix(b"<<<").unwrap_or(v);
    let marker = marker.iter().find(|c| !matches!(c, b' ' | b'\t'));
    marker != Some(&b'\'')
}

/// The name in "${name}" or "${name[...]}"; not an expression like "${a . b}".
fn simple_variable(v: &[u8]) -> Option<&[u8]> {
    let v = v.strip_prefix(b"${")?;
    let is_word = |c: u8| c == b'_' || c >= 0x80 || c.is_ascii_alphanumeric();
    let len = v.iter().take_while(|&&c| is_word(c)).count();
    let is_name = len > 0 && !v[0].is_ascii_digit();
    (is_name && matches!(v.get(len), None | Some(b'}' | b'['))).then(|| &v[..len])
}

/// The "$" that ends v is escaped.
fn ends_with_escape(v: &[u8]) -> bool {
    let slashes = v[..v.len() - 1]
        .iter()
        .rev()
        .take_while(|&&c| c == b'\\')
        .count();
    slashes % 2 == 1
}
