use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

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
        for i in (1..s.len()).rev() {
            // not the operator of "namespace\\foo()"
            if !s.is_keyword(Some(i), b"namespace") || s.is_punct(s.next_meaningful(i), b"\\") {
                continue;
            }
            if s.kind(i - 1) != Kind::Whitespace {
                s.insert_at(i, Token::new(Kind::Whitespace, b"\n"));
                changed = true;
                continue;
            }
            let space = s.space_after_tag(i - 1);
            let v = &s.at(i - 1).value;
            let tag_len = v.len() - space.len();
            let trimmed = match space.iter().rposition(|&c| c == b'\n') {
                Some(line_break) => v[..tag_len + line_break + 1].to_vec(),
                None if tag_len > 0 => v[..tag_len].to_vec(),
                None => b" ".to_vec(),
            };
            if *v != trimmed {
                s.set_value(i - 1, trimmed);
                changed = true;
            }
        }
        changed
    }
}
