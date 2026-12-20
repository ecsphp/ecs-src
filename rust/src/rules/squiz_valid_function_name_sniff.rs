use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{
    Place, Report, ReportOnly, class_name, declaration_name, is_camel_caps, is_function,
    is_magic_method, is_named_after, magic_name, modifiers, place,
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
                Place::Class(class) => check_method(f, report, i, &name, &class_name(f, class)),
                Place::Outside => check_function(report, i, &name),
                Place::Other => {}
            }
        }
    }
}

fn check_method(f: &PhpcsFile, report: &mut Report, i: usize, name: &str, class: &str) {
    let full_name = format!("{class}::{name}");
    if let Some(magic) = magic_name(name) {
        if is_magic_method(&magic) {
            return;
        }
        let message = format!(
            "Method name \"{full_name}\" is invalid; only PHP magic methods should be prefixed with a double underscore"
        );
        report.add(i, "MethodDoubleUnderscore", message);
    }
    if is_named_after(name, class) {
        return;
    }
    let visibility = modifiers(f, i).visibility;
    let is_private = visibility == Some("Private");
    if is_private && !name.starts_with('_') {
        let message =
            format!("Private method name \"{full_name}\" must be prefixed with an underscore");
        report.add(i, "PrivateNoUnderscore", message);
    }
    if let Some(visibility) = visibility
        && !is_private
        && name.starts_with('_')
    {
        let message = format!(
            "{visibility} method name \"{full_name}\" must not be prefixed with an underscore"
        );
        report.add(i, "PublicUnderscore", message);
    }
    if is_camel_caps(name.trim_start_matches('_'), false) {
        return;
    }
    let (code, subject) = match visibility {
        Some(visibility) => ("ScopeNotCamelCaps", format!("{visibility} method")),
        None => ("NotCamelCaps", "Method".to_string()),
    };
    let message = format!("{subject} name \"{full_name}\" is not in camel caps format");
    report.add(i, code, message);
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
