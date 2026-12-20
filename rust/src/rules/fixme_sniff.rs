use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, report_tasks};

/// Reports each FIXME in a comment.
pub struct FixmeSniff;

impl ReportOnly for FixmeSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\Commenting\FixmeSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        report_tasks(f, report, "FIXME");
    }
}
