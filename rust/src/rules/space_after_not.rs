use std::path::Path;

use super::space_after_cast_sniff::put_space_after;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report, report_comment_after};
use crate::sniff_options::{flag, size};
use crate::stream::Stream;

/// Puts one space after "!": "!$a" to "! $a".
#[derive(Clone, Copy)]
pub struct SpaceAfterNot {
    pub spacing: usize,
    pub ignore_newlines: bool,
}

impl Default for SpaceAfterNot {
    fn default() -> Self {
        Self {
            spacing: 1,
            ignore_newlines: false,
        }
    }
}

impl Fixer for SpaceAfterNot {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterNotSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Formatting/SpaceAfterNotSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            spacing: size(options, "spacing", self.spacing),
            ignore_newlines: flag(options, "ignoreNewlines", self.ignore_newlines),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_punct(Some(i), b"!") {
                changed |= put_space_after(s, i, self.spacing, self.ignore_newlines);
            }
            i += 1;
        }
        changed
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for i in (0..f.len()).filter(|&i| f.is(i, b"!")) {
            let options = (self.spacing, self.ignore_newlines);
            report_comment_after(f, &mut report, i, "NOT operator", options);
        }
        report.into_errors()
    }
}
