use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, report_more_than_one};

/// Reports each interface after the first one.
pub struct OneInterfacePerFileSniff;

impl ReportOnly for OneInterfacePerFileSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\OneInterfacePerFileSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        report_more_than_one(
            f,
            report,
            &[b"interface"],
            "Only one interface is allowed in a file",
        );
    }
}
