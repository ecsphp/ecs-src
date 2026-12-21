use std::path::Path;

use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};

/// Reports nothing: the sniff only warns, and ECS drops the warnings of this
/// sniff.
pub struct ForLoopShouldBeWhileLoopSniff;

impl ReportOnly for ForLoopShouldBeWhileLoopSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\ForLoopShouldBeWhileLoopSniff";

    fn check(&self, _: &PhpcsFile, _: &mut Report) {}

    fn reports_on(&self, _: &Path) -> bool {
        false
    }
}
