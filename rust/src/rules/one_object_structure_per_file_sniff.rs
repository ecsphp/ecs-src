use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, report_more_than_one};

/// Reports each class, interface, trait or enum after the first one.
pub struct OneObjectStructurePerFileSniff;

impl ReportOnly for OneObjectStructurePerFileSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\OneObjectStructurePerFileSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let keywords: &[&[u8]] = &[b"class", b"interface", b"trait", b"enum"];
        report_more_than_one(
            f,
            report,
            keywords,
            "Only one object structure is allowed in a file",
        );
    }
}
