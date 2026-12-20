use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_function};
use crate::phpcs_scope::{Code, is_inline_then};

/// Reports a function with more than 20 paths through it.
pub struct CyclomaticComplexitySniff;

impl ReportOnly for CyclomaticComplexitySniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Metrics\CyclomaticComplexitySniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let scopes = f.scopes();
        for i in (0..f.len()).filter(|&i| is_function(f, i)) {
            let (Some(open), Some(close)) = (scopes.scopes[i].opener, scopes.scopes[i].closer)
            else {
                continue;
            };
            let branches = |&j: &usize| {
                BRANCHES.contains(&scopes.codes[j])
                    || f.is_any(j, &[b"??", b"??=", b"?->"])
                    || is_inline_then(f, j)
            };
            let complexity = 1 + (open + 1..close).filter(branches).count();
            if complexity > MAX {
                let message = format!(
                    "Function's cyclomatic complexity ({complexity}) exceeds allowed maximum of {MAX}"
                );
                report.add(i, "MaxExceeded", message);
            }
        }
    }
}

const MAX: usize = 20;

const BRANCHES: &[Code] = &[
    "case",
    "default",
    "catch",
    "if",
    "for",
    "foreach",
    "while",
    "elseif",
    "match_arrow",
];
