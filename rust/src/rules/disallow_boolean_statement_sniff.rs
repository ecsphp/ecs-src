use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_boolean_operator, paren_owner, parens};

/// Reports a boolean operator outside of the parentheses of a condition.
pub struct DisallowBooleanStatementSniff;

impl ReportOnly for DisallowBooleanStatementSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DisallowBooleanStatementSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| is_boolean_operator(f, i)) {
            if parens(f, i).all(|open| paren_owner(f, open).is_none()) {
                report.add(
                    i,
                    "Found",
                    "Boolean operators are not allowed outside of control structure conditions",
                );
            }
        }
    }
}
