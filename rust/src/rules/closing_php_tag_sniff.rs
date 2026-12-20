use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports an open tag without a close tag.
pub struct ClosingPhpTagSniff;

impl ReportOnly for ClosingPhpTagSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\ClosingPHPTagSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let after = f.prev(f.len(), |i| f.kind(i) == Kind::CloseTag);
        let start = after.map_or(0, |close| close + 1);
        for i in (start..f.len()).filter(|&i| f.kind(i) == Kind::OpenTag) {
            let message = "The PHP open tag does not have a corresponding PHP close tag";
            report.add(i, "NotFound", message);
        }
    }
}
