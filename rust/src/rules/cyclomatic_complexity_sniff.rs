use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_function};
use crate::phpcs_scope::{Code, is_inline_then};
use crate::sniff_options::int;

/// Reports a function with too many paths through it.
pub struct CyclomaticComplexitySniff {
    pub absolute_complexity: i64,
}

impl Default for CyclomaticComplexitySniff {
    fn default() -> Self {
        Self {
            absolute_complexity: 20,
        }
    }
}

impl ReportOnly for CyclomaticComplexitySniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Metrics\CyclomaticComplexitySniff";

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        // only for a warning, and ECS drops those of this sniff
        options.get("complexity");
        Some(Box::new(Self {
            absolute_complexity: int(options, "absoluteComplexity", self.absolute_complexity),
        }))
    }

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
            let max = self.absolute_complexity;
            if complexity as i64 > max {
                let message = format!(
                    "Function's cyclomatic complexity ({complexity}) exceeds allowed maximum of {max}"
                );
                report.add(i, "MaxExceeded", message);
            }
        }
    }
}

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
