use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, report_missing_suffix};

/// Reports an interface without "Interface" at the end of its name.
pub struct InterfaceNameSuffixSniff;

impl ReportOnly for InterfaceNameSuffixSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\NamingConventions\InterfaceNameSuffixSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        report_missing_suffix(f, report, "Interface");
    }
}
