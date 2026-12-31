use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_function};
use crate::phpcs_scope::PhpcsScopes;
use crate::sniff_options::int;

/// Reports a function with too many nested levels.
pub struct NestingLevelSniff {
    pub absolute_nesting_level: i64,
}

impl Default for NestingLevelSniff {
    fn default() -> Self {
        Self {
            absolute_nesting_level: 10,
        }
    }
}

impl ReportOnly for NestingLevelSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Metrics\NestingLevelSniff";

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        // only for a warning, and ECS drops those of this sniff
        options.get("nestingLevel");
        let level = int(options, "absoluteNestingLevel", self.absolute_nesting_level);
        Some(Box::new(Self {
            absolute_nesting_level: level,
        }))
    }

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let levels = PhpcsScopes::level_map(f).levels;
        for i in (0..f.len()).filter(|&i| is_function(f, i)) {
            let scope = f.scopes().scopes[i];
            let (Some(open), Some(close)) = (scope.opener, scope.closer) else {
                continue;
            };
            let deepest = (open + 1..close).map(|j| levels[j]).max().unwrap_or(0);
            let level = deepest - levels[i] - 1;
            let max = self.absolute_nesting_level;
            if level as i64 > max {
                let message =
                    format!("Function's nesting level ({level}) exceeds allowed maximum of {max}");
                report.add(i, "MaxExceeded", message);
            }
        }
    }
}
