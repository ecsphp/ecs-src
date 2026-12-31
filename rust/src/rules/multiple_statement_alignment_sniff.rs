use std::path::Path;

use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};

/// Reports nothing: the sniff only warns, and ECS drops the warnings of this
/// sniff.
pub struct MultipleStatementAlignmentSniff;

impl ReportOnly for MultipleStatementAlignmentSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\MultipleStatementAlignmentSniff";

    /// The options change only the warnings.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        for key in ["maxPadding", "alignAtEnd"] {
            options.get(key);
        }
        Some(Box::new(Self))
    }

    fn check(&self, _: &PhpcsFile, _: &mut Report) {}

    fn reports_on(&self, _: &Path) -> bool {
        false
    }
}
