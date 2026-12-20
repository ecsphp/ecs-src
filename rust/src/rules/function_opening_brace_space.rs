use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{after_last_break, file_line_break, function_body, line_breaks};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the blank lines after the opening brace of a function.
/// An empty body stays.
pub struct FunctionOpeningBraceSpace;

impl Fixer for FunctionOpeningBraceSpace {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionOpeningBraceSpaceSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/FunctionOpeningBraceSpaceSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let Some((open, close)) = function_body(s, i) else {
                continue;
            };
            let v = &s.at(open + 1).value;
            if open + 2 < close && s.kind(open + 1) == Kind::Whitespace && line_breaks(v) > 1 {
                let fixed = [file_line_break(s), after_last_break(v)].concat();
                s.set_value(open + 1, fixed);
                changed = true;
            }
        }
        changed
    }
}
