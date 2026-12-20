use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::phpcs_variables::{Variable, variable_name, variables, visibility};

/// Reports properties with a wrong "_" at the start; only private ones have it.
pub struct PearValidVariableNameSniff;

impl ReportOnly for PearValidVariableNameSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\NamingConventions\ValidVariableNameSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for variable in variables(f) {
            let Variable::Property(i) = variable else {
                continue;
            };
            let Some(visibility) = visibility(f, i) else {
                continue;
            };
            let name = variable_name(f, i);
            let get = visibility.get;
            let is_private = get == "Private";
            if is_private && !name.starts_with('_') {
                let message = format!(
                    "Private member variable \"{name}\" must be prefixed with an underscore"
                );
                report.add(i, "PrivateNoUnderscore", message);
            } else if !is_private
                && (visibility.is_given || visibility.has_set)
                && name.starts_with('_')
            {
                let message = format!(
                    "{get} member variable \"{name}\" must not be prefixed with an underscore"
                );
                report.add(i, "PublicUnderscore", message);
            }
        }
    }
}
