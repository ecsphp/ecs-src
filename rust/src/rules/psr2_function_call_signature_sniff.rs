use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_calls::{calls, fix_call};
use crate::phpcs_fixer::fix_file;
use crate::phpcs_functions::has_argument_on_next_line;
use crate::stream::Stream;

/// Like PearFunctionCallSignatureSniff, with each argument on a line of its own
/// once one of them starts a line.
pub struct Psr2FunctionCallSignatureSniff;

impl Fixer for Psr2FunctionCallSignatureSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Methods\FunctionCallSignatureSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/Methods/FunctionCallSignatureSniff.php")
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
                fix_call(
                    f,
                    i,
                    open,
                    has_argument_on_next_line(f, i, open, true),
                    true,
                );
            }
        })
    }
}
