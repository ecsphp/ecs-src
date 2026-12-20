use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, global_calls};

/// Reports functions of PHP that are deprecated in PHP 8.4.
pub struct DeprecatedFunctionsSniff;

impl ReportOnly for DeprecatedFunctionsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\DeprecatedFunctionsSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let names: Vec<&str> = FUNCTIONS.split_whitespace().collect();
        for (i, name) in global_calls(f, &names) {
            report.add_as(
                i,
                "Deprecated",
                format!("Function {name}() has been deprecated"),
            );
        }
    }
}

const FUNCTIONS: &str = include_str!("../php_deprecated_functions.txt");
