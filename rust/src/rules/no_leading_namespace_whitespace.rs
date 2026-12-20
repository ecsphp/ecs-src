use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes indentation before a "namespace" declaration.
pub struct NoLeadingNamespaceWhitespace;

impl Fixer for NoLeadingNamespaceWhitespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\NamespaceNotation\NoLeadingNamespaceWhitespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}NamespaceNotation/NoLeadingNamespaceWhitespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 1..s.len() {
            if !s.at(i).is(Kind::Keyword, b"namespace") {
                continue;
            }
            let prev = s.at(i - 1);
            if prev.kind != Kind::Whitespace {
                continue;
            }
            let Some(nl) = prev.value.iter().rposition(|&c| c == b'\n') else {
                continue;
            };
            if nl + 1 != prev.value.len() {
                let trimmed = prev.value[..=nl].to_vec();
                s.set_value(i - 1, trimmed);
                changed = true;
            }
        }
        changed
    }
}
