use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_function};

/// Reports a function with a name that is declared in another one.
pub struct InnerFunctionsSniff;

impl ReportOnly for InnerFunctionsSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\InnerFunctionsSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| is_function(f, i)) {
            let conditions = f.scopes().conditions(i).into_iter().rev();
            let mut owners =
                conditions.filter(|&j| f.is_keyword(j, b"function") || f.is_class_like(j));
            if owners
                .next()
                .is_some_and(|owner| f.is_keyword(owner, b"function"))
            {
                report.add(i, "NotAllowed", "The use of inner functions is forbidden");
            }
        }
    }
}
