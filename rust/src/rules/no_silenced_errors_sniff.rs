use std::path::Path;

use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::sniff_options::flag;

/// Reports "@", but only as an error: ECS drops the warnings of this sniff.
#[derive(Default)]
pub struct NoSilencedErrorsSniff {
    pub error: bool,
}

/// How many tokens of the statement the message shows.
const CONTEXT_LENGTH: usize = 4;

impl ReportOnly for NoSilencedErrorsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\NoSilencedErrorsSniff";

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            error: flag(options, "error", self.error),
        }))
    }

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.is(i, b"@")) {
            let end = f.scopes().end_of_statement(f, i).min(i + CONTEXT_LENGTH);
            let found: Vec<&[u8]> = (i..end).map(|j| f.content(j)).collect();
            let found = String::from_utf8_lossy(&found.concat()).replace(['\t', '\n', '\r'], " ");
            let message = format!("Silencing errors is forbidden; found: {found}...");
            report.add(i, "Forbidden", message);
        }
    }

    fn reports_on(&self, _: &Path) -> bool {
        self.error
    }
}
