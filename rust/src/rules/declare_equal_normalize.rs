use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the spaces around "=" in a declare header.
pub struct DeclareEqualNormalize;

impl Fixer for DeclareEqualNormalize {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\DeclareEqualNormalizeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/DeclareEqualNormalizeFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_punct(Some(i), b"=") && is_inside_declare(s, i) {
                if i + 1 < s.len() && s.kind(i + 1) == Kind::Whitespace {
                    s.remove_at(i + 1);
                    changed = true;
                }
                if s.kind(i - 1) == Kind::Whitespace {
                    s.remove_at(i - 1);
                    i -= 1;
                    changed = true;
                }
            }
            i += 1;
        }
        changed
    }
}

fn is_inside_declare(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    for j in (0..i).rev() {
        let t = s.at(j);
        if t.kind != Kind::Punct {
            continue;
        }
        match t.value.as_slice() {
            b")" => depth += 1,
            b"(" if depth == 0 => return s.is_keyword(s.prev_non_whitespace(j), b"declare"),
            b"(" => depth -= 1,
            b";" if depth == 0 => return false,
            _ => {}
        }
    }
    false
}
