use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, report_missing_suffix};

/// Reports a trait without "Trait" at the end of its name.
pub struct TraitNameSuffixSniff;

impl ReportOnly for TraitNameSuffixSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\NamingConventions\TraitNameSuffixSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        report_missing_suffix(f, report, "Trait");
    }
}
