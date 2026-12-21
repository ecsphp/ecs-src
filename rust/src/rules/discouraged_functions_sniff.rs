use std::path::Path;

use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};

/// Reports nothing with the default options: its functions are only warnings,
/// and ECS drops the warnings of this sniff.
pub struct DiscouragedFunctionsSniff;

impl ReportOnly for DiscouragedFunctionsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DiscouragedFunctionsSniff";

    fn check(&self, _: &PhpcsFile, _: &mut Report) {}

    fn reports_on(&self, _: &Path) -> bool {
        false
    }
}
