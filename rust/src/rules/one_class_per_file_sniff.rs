use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, report_more_than_one};

/// Reports each class after the first one.
pub struct OneClassPerFileSniff;

impl ReportOnly for OneClassPerFileSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\OneClassPerFileSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        report_more_than_one(
            f,
            report,
            &[b"class"],
            "Only one class is allowed in a file",
        );
    }
}
