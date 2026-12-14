use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Ensures the file ends with exactly one newline.
pub struct SingleBlankLineAtEof;

impl Fixer for SingleBlankLineAtEof {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\SingleBlankLineAtEofFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/SingleBlankLineAtEofFixer.php")
    }

    fn priority(&self) -> i32 {
        -100
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let Some(last) = s.len().checked_sub(1) else {
            return false;
        };
        let t = s.at(last);
        // a file ending in inline HTML or a tag keeps its ending
        if matches!(t.kind, Kind::InlineHtml | Kind::CloseTag | Kind::OpenTag) {
            return false;
        }
        if t.kind == Kind::Whitespace {
            if t.value != b"\n" {
                s.set_value(last, b"\n".to_vec());
                return true;
            }
            return false;
        }
        // the last token may already carry a trailing newline (a comment)
        if t.value.ends_with(b"\n") {
            return false;
        }
        s.insert_at(s.len(), Token::new(Kind::Whitespace, b"\n".to_vec()));
        true
    }
}
