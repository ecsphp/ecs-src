use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_fixer::fix_file;
use crate::phpcs_functions::{Function, lay_out_parameters, place_brace, space_head};
use crate::stream::Stream;

/// Lays out a function: parameters over several lines indented with ") {" on one
/// line, else the brace on the next line, or on the same one for a closure.
pub struct PearFunctionDeclarationSniff;

impl Fixer for PearFunctionDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Functions\FunctionDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PEAR/Sniffs/Functions/FunctionDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for function in (0..f.len()).filter_map(|i| Function::at(f, i)) {
                space_head(f, &function);
                if function.spans_lines(f) {
                    lay_out_parameters(f, &function);
                } else {
                    place_brace(f, &function);
                }
            }
        })
    }
}
