use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, declares_class_like, is_function};

/// Reports code or a comment behind the "}" of a class or function.
pub struct Psr12ClosingBraceSniff;

impl ReportOnly for Psr12ClosingBraceSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\ClosingBraceSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in 0..f.len() {
            let scope = f.scopes().scopes[i];
            if scope.condition != Some(i) || !is_function(f, i) && !declares_class_like(f, i) {
                continue;
            }
            if let Some(close) = scope.closer
                && let Some(next) = f.next_non_space(close + 1)
                && f.line(next) == f.line(close)
            {
                let message = "Closing brace must not be followed by any comment or statement on the same line";
                report.add(close, "StatementAfter", message);
            }
        }
    }
}
