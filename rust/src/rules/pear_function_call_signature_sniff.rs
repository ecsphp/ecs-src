use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_calls::{calls, fix_call};
use crate::phpcs_fixer::fix_file;
use crate::stream::Stream;

/// No space around the parentheses of a call, and the arguments of a call over
/// several lines indented on lines of their own.
pub struct PearFunctionCallSignatureSniff;

impl Fixer for PearFunctionCallSignatureSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Functions\FunctionCallSignatureSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PEAR/Sniffs/Functions/FunctionCallSignatureSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for (i, open) in calls(f) {
                let spans_lines = f
                    .closer(open)
                    .is_some_and(|close| f.line(close) != f.line(open));
                fix_call(f, i, open, spans_lines, false);
            }
        })
    }
}
