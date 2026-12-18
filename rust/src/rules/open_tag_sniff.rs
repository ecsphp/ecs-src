use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::line_end;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Moves what follows the opening tag of a file that is only PHP to its own line.
pub struct OpenTagSniff;

impl Fixer for OpenTagSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\OpenTagSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Files/OpenTagSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if s.is_empty()
            || s.kind(0) != Kind::OpenTag
            || s.at(0).value == b"<?="
            || s.next_non_whitespace(0).is_none()
            || s.tokens().iter().any(|t| t.kind == Kind::InlineHtml)
        {
            return false;
        }
        let eol = line_end(s);
        if s.kind(1) != Kind::Whitespace {
            s.insert_at(1, Token::new(Kind::Whitespace, eol));
        } else if s.at(1).value.iter().any(|c| matches!(c, b'\r' | b'\n')) {
            return false;
        } else {
            s.set_value(1, eol);
        }
        true
    }
}
