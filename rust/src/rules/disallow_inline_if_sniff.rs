use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::phpcs_scope::is_inline_then;

/// Reports each ternary.
pub struct DisallowInlineIfSniff;

impl ReportOnly for DisallowInlineIfSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DisallowInlineIfSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| is_inline_then(f, i)) {
            report.add(i, "Found", "Inline IF statements are not allowed");
        }
    }
}
