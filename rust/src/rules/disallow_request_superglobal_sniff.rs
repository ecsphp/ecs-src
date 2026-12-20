use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports each $_REQUEST.
pub struct DisallowRequestSuperglobalSniff;

impl ReportOnly for DisallowRequestSuperglobalSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\DisallowRequestSuperglobalSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in 0..f.len() {
            if f.kind(i) == Kind::Variable && *f.orig(i) == *b"$_REQUEST" {
                report.add(
                    i,
                    "Found",
                    "The $_REQUEST superglobal should not be used; use $_GET, $_POST, or $_COOKIE instead",
                );
            }
        }
    }
}
