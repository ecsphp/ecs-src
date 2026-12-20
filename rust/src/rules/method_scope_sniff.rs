use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{
    Place, Report, ReportOnly, declaration_name, is_function, modifiers, place,
};

/// Reports a method without a visibility.
pub struct MethodScopeSniff;

impl ReportOnly for MethodScopeSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Scope\MethodScopeSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| is_function(f, i)) {
            if matches!(place(f, i), Place::Class(_))
                && modifiers(f, i).visibility.is_none()
                && let Some(name) = declaration_name(f, i)
            {
                let message = format!("Visibility must be declared on method \"{name}\"");
                report.add(i, "Missing", message);
            }
        }
    }
}
