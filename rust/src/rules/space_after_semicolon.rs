use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts a single space after a semicolon followed by code on the same line:
/// "$a=1;$b=2;" -> "$a=1; $b=2;".
pub struct SpaceAfterSemicolon;

impl Fixer for SpaceAfterSemicolon {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Semicolon\SpaceAfterSemicolonFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Semicolon/SpaceAfterSemicolonFixer.php")
    }

    fn priority(&self) -> i32 {
        -1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i + 1 < s.len() {
            if s.is_punct(Some(i), b";") {
                let next = s.at(i + 1);
                if next.kind != Kind::Whitespace {
                    if !next.is(Kind::Punct, b")") && next.kind != Kind::InlineHtml {
                        s.insert_at(i + 1, Token::new(Kind::Whitespace, b" "));
                        changed = true;
                    }
                } else if i + 2 < s.len()
                    && next.value != b" "
                    && next.value.iter().all(|c| matches!(c, b' ' | b'\t'))
                {
                    let after = s.at(i + 2);
                    if !after.is_comment() && !after.is(Kind::Punct, b")") {
                        s.set_value(i + 1, b" ");
                        changed = true;
                    }
                }
            }
            i += 1;
        }
        changed
    }
}
