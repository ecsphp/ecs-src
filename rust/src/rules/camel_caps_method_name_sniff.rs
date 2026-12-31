use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{
    Place, Report, ReportOnly, class_name, declaration_name, is_camel_caps, is_function,
    is_magic_method, is_soap_method, magic_name, place,
};

/// Reports a name of a method that is not in camel caps.
pub struct CamelCapsMethodNameSniff;

impl ReportOnly for CamelCapsMethodNameSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\PSR1\Sniffs\Methods\CamelCapsMethodNameSniff";

    /// The sniff inherits "strict", but does not use it.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        options.get("strict");
        Some(Box::new(Self))
    }

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| is_function(f, i)) {
            let Place::Class(class) = place(f, i) else {
                continue;
            };
            let Some(name) = declaration_name(f, i) else {
                continue;
            };
            let rest = name.trim_start_matches('_');
            let is_magic =
                magic_name(&name).is_some_and(|v| is_magic_method(&v) || is_soap_method(&v));
            if !is_magic && !rest.is_empty() && !is_camel_caps(rest, false) {
                let class = class_name(f, class);
                let message =
                    format!("Method name \"{class}::{name}\" is not in camel caps format");
                report.add(i, "NotCamelCaps", message);
            }
        }
    }
}
