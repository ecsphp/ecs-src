use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::{has_open_tag, last_token, line_end};
use crate::stream::Stream;
use crate::token::Token;

/// Removes the line breaks at the end of the file.
pub struct EndFileNoNewlineSniff;

impl Fixer for EndFileNoNewlineSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\EndFileNoNewlineSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Files/EndFileNoNewlineSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let eol = line_end(s);
        let Some(last) = last_token(s).filter(|&last| s.at(last).value.ends_with(eol)) else {
            return false;
        };
        // what follows is data
        let is_halt = |t: &Token| t.value.eq_ignore_ascii_case(b"__halt_compiler");
        if !has_open_tag(s, true) || s.tokens().iter().any(is_halt) {
            return false;
        }
        for i in (1..=last).rev() {
            let v = &s.at(i).value;
            let end = v
                .iter()
                .rposition(|c| !eol.contains(c))
                .map_or(0, |p| p + 1);
            let kept = v[..end].to_vec();
            s.set_value(i, kept);
            if end > 0 {
                break;
            }
        }
        true
    }
}
