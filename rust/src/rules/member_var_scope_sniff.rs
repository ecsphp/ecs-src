use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, text};
use crate::phpcs_variables::{Variable, variables, visibility};

/// Reports a property without a visibility.
pub struct MemberVarScopeSniff;

impl ReportOnly for MemberVarScopeSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Scope\MemberVarScopeSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for variable in variables(f) {
            let Variable::Property(i) = variable else {
                continue;
            };
            let Some(visibility) = visibility(f, i) else {
                continue;
            };
            if visibility.is_given {
                continue;
            }
            let name = text(f, i);
            if visibility.has_set {
                let message =
                    format!("Read scope modifier not specified for member variable \"{name}\"");
                report.add(i, "AsymReadMissing", message);
            } else {
                let message =
                    format!("Scope modifier not specified for member variable \"{name}\"");
                report.add(i, "Missing", message);
            }
        }
    }
}
