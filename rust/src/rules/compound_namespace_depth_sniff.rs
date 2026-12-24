use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::sniff_options::int;
use crate::token::Kind;

/// Reports names with more than two parts in a grouped use statement.
#[derive(Clone, Copy)]
pub struct CompoundNamespaceDepthSniff {
    pub max_depth: i64,
}

impl Default for CompoundNamespaceDepthSniff {
    fn default() -> Self {
        Self { max_depth: 2 }
    }
}

impl ReportOnly for CompoundNamespaceDepthSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Namespaces\CompoundNamespaceDepthSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let max = self.max_depth;
        let codes = &f.scopes().codes;
        for open in (0..f.len()).filter(|&i| codes[i] == "open_use_group") {
            let Some(close) = f.next(open + 1, |i| codes[i] == "close_use_group") else {
                continue;
            };
            let mut depth: i64 = 1;
            for i in open + 1..=close {
                if i == close || f.is(i, b",") {
                    if depth > max {
                        let message =
                            format!("Compound namespaces cannot have a depth more than {max}");
                        report.add(i, "TooDeep", message);
                    }
                    depth = 1;
                } else if f.kind(i) == Kind::Ident || f.is(i, b"\\") {
                    depth += f.orig(i).iter().filter(|&&c| c == b'\\').count() as i64;
                }
            }
        }
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            max_depth: int(options, "maxDepth", self.max_depth),
        }))
    }
}
