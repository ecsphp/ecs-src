use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};

/// Reports "and" and "or".
pub struct ValidLogicalOperatorsSniff;

impl ReportOnly for ValidLogicalOperatorsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Operators\ValidLogicalOperatorsSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in 0..f.len() {
            let (word, operator) = match () {
                () if f.is_keyword(i, b"and") => ("and", "&&"),
                () if f.is_keyword(i, b"or") => ("or", "||"),
                () => continue,
            };
            let message =
                format!("Logical operator \"{word}\" is prohibited; use \"{operator}\" instead");
            report.add(i, "NotAllowed", message);
        }
    }
}
