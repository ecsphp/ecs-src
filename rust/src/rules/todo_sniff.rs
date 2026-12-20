use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, report_tasks};

/// Reports each TODO in a comment.
pub struct TodoSniff;

impl ReportOnly for TodoSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\Commenting\TodoSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        report_tasks(f, report, "TODO");
    }
}
