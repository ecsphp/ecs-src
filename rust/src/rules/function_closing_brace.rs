use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{after_last_break, function_body, line_breaks, through_first_break};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the blank lines before the closing brace of a function.
pub struct FunctionClosingBrace;

impl Fixer for FunctionClosingBrace {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Methods\FunctionClosingBraceSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/Methods/FunctionClosingBraceSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let Some((_, close)) = function_body(s, i) else {
                continue;
            };
            let v = &s.at(close - 1).value;
            if s.kind(close - 1) == Kind::Whitespace && line_breaks(v) > 1 {
                let fixed = [through_first_break(v), after_last_break(v)].concat();
                s.set_value(close - 1, fixed);
                changed = true;
            }
        }
        changed
    }
}
