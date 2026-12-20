use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{
    Place, Report, ReportOnly, class_name, declaration_name, is_camel_caps, is_function,
    magic_name, place, report_method_name,
};

/// Reports names of functions that are not in camel caps or have wrong underscores.
pub struct SquizValidFunctionNameSniff;

impl ReportOnly for SquizValidFunctionNameSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\NamingConventions\ValidFunctionNameSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| is_function(f, i)) {
            let Some(name) = declaration_name(f, i) else {
                continue;
            };
            match place(f, i) {
                Place::Class(class) => {
                    report_method_name(f, report, i, &name, &class_name(f, class))
                }
                Place::Outside => check_function(report, i, &name),
                Place::Other => {}
            }
        }
    }
}

fn check_function(report: &mut Report, i: usize, name: &str) {
    let mut rest = name;
    if magic_name(name).is_some() {
        rest = name.trim_start_matches('_');
        let message = format!(
            "Function name \"{name}\" is invalid; only PHP magic methods should be prefixed with a double underscore"
        );
        report.add(i, "DoubleUnderscore", message);
    }
    if !is_camel_caps(rest, false) {
        let message = format!("Function name \"{name}\" is not in camel caps format");
        report.add(i, "NotCamelCaps", message);
    }
}
