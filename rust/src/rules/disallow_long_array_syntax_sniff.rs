use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report};
use crate::stream::Stream;

/// Writes "array(1, 2)" as "[1, 2]" and keeps a comment after "array".
pub struct DisallowLongArraySyntaxSniff;

impl Fixer for DisallowLongArraySyntaxSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\DisallowLongArraySyntaxSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Arrays/DisallowLongArraySyntaxSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if s.is_keyword(Some(i), b"array")
                && let Some(open) = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"("))
                && let Some(close) = s.match_forward(open)
            {
                s.set_value(close, b"]");
                s.set_value(open, b"[");
                s.remove_at(i);
                changed = true;
            }
        }
        changed
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for i in (0..f.len()).filter(|&i| f.is_keyword(i, b"array")) {
            let next = f.next_effective(i + 1);
            if next.is_none_or(|next| f.is(next, b"(") && f.closer(next).is_none()) {
                let message = "Short array syntax must be used to define arrays";
                report.add(i, "Found", message);
            }
        }
        report.into_errors()
    }
}
