use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_boolean_operator};

/// Reports a boolean operator outside of the parentheses of a condition.
pub struct DisallowBooleanStatementSniff;

impl ReportOnly for DisallowBooleanStatementSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DisallowBooleanStatementSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let scopes = f.scopes();
        for i in (0..f.len()).filter(|&i| is_boolean_operator(f, i)) {
            let mut parens = std::iter::successors(scopes.paren(i), |&open| scopes.paren(open));
            if !parens.any(|open| has_owner(f, open)) {
                report.add(
                    i,
                    "Found",
                    "Boolean operators are not allowed outside of control structure conditions",
                );
            }
        }
    }
}

/// The "(" belongs to a keyword.
fn has_owner(f: &PhpcsFile, open: usize) -> bool {
    let prev = f.prev_effective(open);
    f.scopes().paren_owner(open).is_some()
        || f.is_keyword(prev, b"fn")
        || (f.is_keyword(prev, b"class")
            && f.is_keyword(prev.and_then(|p| f.prev_effective(p)), b"new"))
}
