use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};

/// Reports an empty catch block without a comment.
pub struct EmptyCatchCommentSniff;

impl ReportOnly for EmptyCatchCommentSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\EmptyCatchCommentSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.is_keyword(i, b"catch")) {
            let scope = f.scopes().scopes[i];
            if scope.condition == Some(i)
                && let (Some(open), Some(close)) = (scope.opener, scope.closer)
                && (open + 1..close).all(|j| f.is_space(j))
            {
                report.add(
                    open,
                    "Missing",
                    "Empty CATCH statement must have a comment to explain why the exception is not handled",
                );
            }
        }
    }
}
