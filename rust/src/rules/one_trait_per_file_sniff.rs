use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, report_more_than_one};

/// Reports each trait after the first one.
pub struct OneTraitPerFileSniff;

impl ReportOnly for OneTraitPerFileSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\OneTraitPerFileSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        report_more_than_one(
            f,
            report,
            &[b"trait"],
            "Only one trait is allowed in a file",
        );
    }
}
