use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, text};
use crate::token::Kind;

/// Reports a parameter that a function declares twice.
pub struct FunctionDuplicateArgumentSniff;

impl ReportOnly for FunctionDuplicateArgumentSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\FunctionDuplicateArgumentSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.is_named_function(i)) {
            let Some(close) = f.scopes().paren_closer(i) else {
                continue;
            };
            let mut names = Vec::new();
            let open = f.partner(close).unwrap_or(close);
            for j in (open..close).filter(|&j| f.kind(j) == Kind::Variable) {
                if names.contains(&f.orig(j)) {
                    let name = text(f, j);
                    let message = format!(
                        "Variable \"{name}\" appears more than once in function declaration"
                    );
                    report.add(j, "Found", message);
                } else {
                    names.push(f.orig(j));
                }
            }
        }
    }
}
