use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};

/// Fixes nothing with the default options, where "fixable" is off.
pub struct ClassConstantVisibility;

impl ReportOnly for ClassConstantVisibility {
    const NAME: &'static str =
        r"SlevomatCodingStandard\Sniffs\Classes\ClassConstantVisibilitySniff";

    fn check(&self, _: &PhpcsFile, _: &mut Report) {}
}
