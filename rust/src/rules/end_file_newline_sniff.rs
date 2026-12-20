use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::{end_line, has_open_tag, last_token, line_end};
use crate::stream::Stream;

/// Ends a file that has PHP code with a line break.
pub struct EndFileNewlineSniff;

impl Fixer for EndFileNewlineSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\EndFileNewlineSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Files/EndFileNewlineSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !has_open_tag(s, true) {
            return false;
        }
        let end = line_end(s);
        match last_token(s).filter(|&i| !s.at(i).value.ends_with(end)) {
            Some(last) => {
                end_line(s, last, end);
                true
            }
            None => false,
        }
    }
}
