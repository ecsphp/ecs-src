use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, global_calls};

/// Reports sizeof() and delete().
pub struct ForbiddenFunctionsSniff;

impl ReportOnly for ForbiddenFunctionsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\ForbiddenFunctionsSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for (i, name) in global_calls(f, &["sizeof", "delete"]) {
            let other = if name == "sizeof" { "count" } else { "unset" };
            let message =
                format!("The use of function {name}() is forbidden; use {other}() instead");
            report.add(i, "FoundWithAlternative", message);
        }
    }
}
