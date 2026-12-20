use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_camel_caps, text};
use crate::phpcs_variables::{
    Variable, accessed_property, is_in_class, is_reserved, is_well_named, names_in, variable_name,
    variables, visibility,
};

/// Reports variables that are not in camel caps, and properties with a wrong "_".
pub struct SquizValidVariableNameSniff;

impl ReportOnly for SquizValidVariableNameSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\NamingConventions\ValidVariableNameSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for variable in variables(f) {
            match variable {
                Variable::Property(i) => check_property(f, report, i),
                Variable::Plain(i) => check_variable(f, report, i),
                Variable::InString(i) => {
                    for name in names_in(f.orig(i), true) {
                        if !is_well_named(&name) {
                            report.add(i, "StringNotCamelCaps", not_camel_caps("Variable", &name));
                        }
                    }
                }
            }
        }
    }
}

fn not_camel_caps(kind: &str, name: &str) -> String {
    format!("{kind} \"{name}\" is not in valid camel caps format")
}

fn check_property(f: &PhpcsFile, report: &mut Report, i: usize) {
    let Some(visibility) = visibility(f, i) else {
        return;
    };
    let name = variable_name(f, i);
    let get = visibility.get;
    if get != "Private" && name.starts_with('_') {
        let message =
            format!("{get} member variable \"{name}\" must not contain a leading underscore");
        report.add(i, "PublicHasUnderscore", message);
    } else if get == "Private" && !name.starts_with('_') {
        let message =
            format!("Private member variable \"{name}\" must contain a leading underscore");
        report.add(i, "PrivateNoUnderscore", message);
    }
    if !is_camel_caps(name.trim_start_matches('_'), false) {
        report.add(
            i,
            "MemberNotCamelCaps",
            not_camel_caps("Member variable", &name),
        );
    }
}

fn check_variable(f: &PhpcsFile, report: &mut Report, i: usize) {
    let name = variable_name(f, i);
    if is_reserved(&name) {
        return;
    }
    let is_valid = |name: &str| is_camel_caps(name.strip_prefix('_').unwrap_or(name), false);
    if let Some(property) = accessed_property(f, i) {
        let name = text(f, property);
        if !is_valid(&name) {
            report.add(
                property,
                "MemberNotCamelCaps",
                not_camel_caps("Member variable", &name),
            );
        }
    }
    if f.is(f.prev_non_space(i), b"::") {
        if !is_valid(&name) {
            let name = text(f, i);
            report.add(
                i,
                "MemberNotCamelCaps",
                not_camel_caps("Member variable", &name),
            );
        }
        return;
    }
    let is_valid = is_camel_caps(&name, false) || is_valid(&name) && is_in_class(f, i);
    if !is_valid {
        report.add(i, "NotCamelCaps", not_camel_caps("Variable", &name));
    }
}
