use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_function};
use crate::phpcs_scope::PhpcsScopes;

/// Reports a function with more than 10 nested levels.
pub struct NestingLevelSniff;

impl ReportOnly for NestingLevelSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Metrics\NestingLevelSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let levels = PhpcsScopes::level_map(f).levels;
        for i in (0..f.len()).filter(|&i| is_function(f, i)) {
            let scope = f.scopes().scopes[i];
            let (Some(open), Some(close)) = (scope.opener, scope.closer) else {
                continue;
            };
            let deepest = (open + 1..close).map(|j| levels[j]).max().unwrap_or(0);
            let level = deepest - levels[i] - 1;
            if level > 10 {
                let message =
                    format!("Function's nesting level ({level}) exceeds allowed maximum of 10");
                report.add(i, "MaxExceeded", message);
            }
        }
    }
}
