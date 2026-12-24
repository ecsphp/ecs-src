use super::forbidden_functions_sniff::Forbidden;
use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};

/// Reports functions of PHP that are deprecated in PHP 8.4.
#[derive(Clone, Default)]
pub struct DeprecatedFunctionsSniff {
    pub options: Option<Forbidden>,
}

impl ReportOnly for DeprecatedFunctionsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\DeprecatedFunctionsSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let forbidden = self.options.clone().unwrap_or_else(defaults);
        for (i, name, _) in forbidden.calls(f) {
            report.add_as(
                i,
                "Deprecated",
                format!("Function {name}() has been deprecated"),
            );
        }
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let forbidden = self.options.clone().unwrap_or_else(defaults);
        Some(Box::new(Self {
            options: Some(forbidden.with_config(options)),
        }))
    }
}

fn defaults() -> Forbidden {
    Forbidden {
        functions: FUNCTIONS
            .split_whitespace()
            .map(|name| (name.to_string(), None))
            .collect(),
        is_warning: false,
    }
}

const FUNCTIONS: &str = include_str!("../php_deprecated_functions.txt");
