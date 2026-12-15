use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Ensures one blank line after "namespace X;".
pub struct BlankLineAfterNamespace;

impl Fixer for BlankLineAfterNamespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\NamespaceNotation\BlankLineAfterNamespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}NamespaceNotation/BlankLineAfterNamespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        -20
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_keyword(Some(i), b"namespace") && !s.is_member_name(i) {
                changed |= separate(s, i);
            }
            i += 1;
        }
        changed
    }
}

fn separate(s: &mut Stream, namespace: usize) -> bool {
    let end =
        (namespace + 1..s.len()).find(|&j| s.is_punct(Some(j), b"{") || s.is_punct(Some(j), b";"));
    // "namespace X { }" has no ";", and nothing needs separating at the end
    let Some(semicolon) =
        end.filter(|&j| s.is_punct(Some(j), b";") && s.next_non_whitespace(j).is_some())
    else {
        return false;
    };
    let next = s.at(semicolon + 1);
    if next.kind != Kind::Whitespace {
        s.insert_at(semicolon + 1, Token::new(Kind::Whitespace, b"\n\n"));
        return true;
    }
    if !next.has_newline() || next.value == b"\n\n" {
        return false;
    }
    s.set_value(semicolon + 1, b"\n\n");
    true
}
