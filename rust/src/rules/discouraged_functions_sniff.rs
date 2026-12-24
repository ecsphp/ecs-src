use std::path::Path;

use super::forbidden_functions_sniff::{Forbidden, message};
use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};

/// Reports nothing with the default options: its functions are only warnings,
/// and ECS drops the warnings of this sniff.
#[derive(Clone, Default)]
pub struct DiscouragedFunctionsSniff {
    pub options: Option<Forbidden>,
}

impl ReportOnly for DiscouragedFunctionsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DiscouragedFunctionsSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let Some(forbidden) = &self.options else {
            return;
        };
        for (i, name, other) in forbidden.calls(f) {
            let (code, message) = message(&name, other);
            report.add(i, code, message);
        }
    }

    fn reports_on(&self, _: &Path) -> bool {
        self.options.as_ref().is_some_and(Forbidden::reports)
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let forbidden = self.options.clone().unwrap_or_else(|| Forbidden {
            functions: ["error_log", "print_r", "var_dump"]
                .map(|name| (name.to_string(), None))
                .to_vec(),
            is_warning: true,
        });
        Some(Box::new(Self {
            options: Some(forbidden.with_config(options)),
        }))
    }
}
