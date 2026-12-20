use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{
    Place, Report, ReportOnly, capitalized, class_name, declaration_name, is_camel_caps,
    is_function, magic_name, place, report_method_name,
};

/// Reports names of functions that are not in the format of PEAR: "Package_doThis".
pub struct PearValidFunctionNameSniff;

impl ReportOnly for PearValidFunctionNameSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\NamingConventions\ValidFunctionNameSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| is_function(f, i)) {
            let Some(name) = declaration_name(f, i) else {
                continue;
            };
            match place(f, i) {
                Place::Class(class) => {
                    report_method_name(f, report, i, &name, &class_name(f, class));
                }
                Place::Outside => check_function(report, i, &name),
                Place::Other => {}
            }
        }
    }
}

fn check_function(report: &mut Report, i: usize, name: &str) {
    if name.trim_start_matches('_').is_empty() {
        return;
    }
    let invalid = format!("Function name \"{name}\" is invalid");
    if let Some(magic) = magic_name(name) {
        if magic == "autoload" {
            return;
        }
        let message = format!(
            "{invalid}; only PHP magic methods should be prefixed with a double underscore"
        );
        report.add(i, "FunctionDoubleUnderscore", message);
    }
    let (package, own) = name.rsplit_once('_').unwrap_or(("", name));
    let package = package.trim_start_matches('_');
    if !package.is_empty() && name.starts_with('_') {
        let message =
            format!("{invalid}; only private methods should be prefixed with an underscore");
        report.add(i, "FunctionUnderscore", message);
    }
    let starts_small = |v: &str| v.starts_with(|c: char| c.is_ascii_lowercase());
    if !package.is_empty() && starts_small(name) {
        let message = format!(
            "Function name \"{name}\" is prefixed with a package name but does not begin with a capital letter"
        );
        report.add(i, "FunctionNoCapital", message);
    }
    if own.is_empty() {
        let message = format!("Function name \"{name}\" is not valid; name appears incomplete");
        report.add(i, "FunctionInvalid", message);
        return;
    }
    let is_own_valid = is_camel_caps(own, false);
    let words = || {
        package
            .split('_')
            .filter(|word| !word.is_empty() && *word != "0")
    };
    let is_package_valid = !words().any(starts_small);
    if is_own_valid && is_package_valid {
        return;
    }
    let mut suggested = own.to_string();
    if !is_own_valid && let Some(first) = suggested.get_mut(..1) {
        first.make_ascii_lowercase();
    }
    if !package.is_empty() {
        let package = if is_package_valid {
            package.trim_end_matches('_').to_string()
        } else {
            words().map(capitalized).collect::<Vec<_>>().join("_")
        };
        suggested = format!("{package}_{suggested}");
    }
    let message = format!("{invalid}; consider \"{suggested}\" instead");
    report.add(i, "FunctionNameInvalid", message);
}
