use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{
    Place, Report, ReportOnly, class_name, declaration_name, is_camel_caps, is_function,
    is_magic_method, is_named_after, is_soap_method, magic_name, modifiers, place,
};
use crate::sniff_options::flag;

/// Reports names of functions and methods that are not in camel caps, or start with a double
/// underscore without being magic.
pub struct CamelCapsFunctionNameSniff {
    /// Two capitals in a row are wrong.
    pub strict: bool,
}

impl Default for CamelCapsFunctionNameSniff {
    fn default() -> Self {
        Self { strict: true }
    }
}

impl ReportOnly for CamelCapsFunctionNameSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\NamingConventions\CamelCapsFunctionNameSniff";

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            strict: flag(options, "strict", self.strict),
        }))
    }

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| is_function(f, i)) {
            let Some(name) = declaration_name(f, i) else {
                continue;
            };
            match place(f, i) {
                Place::Class(class) => {
                    self.check_method(f, report, i, &name, &class_name(f, class));
                }
                Place::Outside => self.check_function(report, i, &name),
                Place::Other => {}
            }
        }
    }
}

impl CamelCapsFunctionNameSniff {
    fn check_method(&self, f: &PhpcsFile, report: &mut Report, i: usize, name: &str, class: &str) {
        let full_name = format!("{class}::{name}");
        if let Some(magic) = magic_name(name) {
            if is_magic_method(&magic) || is_soap_method(&magic) {
                return;
            }
            let message = format!(
                "Method name \"{full_name}\" is invalid; only PHP magic methods should be prefixed with a double underscore"
            );
            report.add(i, "MethodDoubleUnderscore", message);
        }
        if is_named_after(name, class) || is_camel_caps(name.trim_start_matches('_'), self.strict) {
            return;
        }
        let (code, subject) = match modifiers(f, i).visibility {
            Some(visibility) => ("ScopeNotCamelCaps", format!("{visibility} method")),
            None => ("NotCamelCaps", "Method".to_string()),
        };
        let message = format!("{subject} name \"{full_name}\" is not in camel caps format");
        report.add(i, code, message);
    }

    fn check_function(&self, report: &mut Report, i: usize, name: &str) {
        if let Some(magic) = magic_name(name) {
            if magic == "autoload" {
                return;
            }
            let message = format!(
                "Function name \"{name}\" is invalid; only PHP magic methods should be prefixed with a double underscore"
            );
            report.add(i, "FunctionDoubleUnderscore", message);
        }
        if !is_camel_caps(name.trim_start_matches('_'), self.strict) {
            let message = format!("Function name \"{name}\" is not in camel caps format");
            report.add(i, "NotCamelCaps", message);
        }
    }
}
