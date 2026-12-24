use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Lowercases (or with `upper`, uppercases) true, false and null.
#[derive(Clone, Copy, Default)]
pub struct ConstantCase {
    pub upper: bool,
}

impl Fixer for ConstantCase {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\ConstantCaseFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/ConstantCaseFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(case) = options.get("case").and_then(Value::as_str) {
            f.upper = case == "upper";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind != Kind::Ident {
                continue;
            }
            let lower = t.value.to_ascii_lowercase();
            if !matches!(lower.as_slice(), b"true" | b"false" | b"null") || !is_fixable(s, i) {
                continue;
            }
            let want = if self.upper {
                lower.to_ascii_uppercase()
            } else {
                lower
            };
            if want != s.at(i).value {
                s.set_value(i, want);
                changed = true;
            }
        }
        changed
    }
}

/// PHP-CS-Fixer's list of places where it keeps true, false or null as
/// written. Like the PHP fixer, it still changes "class NULL {}".
fn is_fixable(s: &Stream, i: usize) -> bool {
    let (prev, next) = (s.prev_meaningful(i), s.next_meaningful(i));
    for word in [
        &b"extends"[..],
        b"implements",
        b"instanceof",
        b"namespace",
        b"new",
    ] {
        if s.is_keyword(prev, word) {
            return false;
        }
    }
    for op in [&b"::"[..], b"->", b"?->", b"\\"] {
        if s.is_punct(prev, op) {
            return false;
        }
    }
    if s.is_keyword(prev, b"case") && s.is_punct(next, b";") {
        return false;
    }
    // a named argument "f(null: 1)"
    if s.is_punct(next, b":") && (s.is_punct(prev, b"(") || s.is_punct(prev, b",")) {
        return false;
    }
    !s.is_punct(next, b"::") && !s.is_punct(next, b"\\") && !s.is_punct(next, b"=")
}
