use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports names with more than two parts in a grouped use statement.
pub struct CompoundNamespaceDepthSniff;

impl ReportOnly for CompoundNamespaceDepthSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Namespaces\CompoundNamespaceDepthSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        const MAX: usize = 2;
        let codes = &f.scopes().codes;
        for open in (0..f.len()).filter(|&i| codes[i] == "open_use_group") {
            let Some(close) = f.next(open + 1, |i| codes[i] == "close_use_group") else {
                continue;
            };
            let mut depth = 1;
            for i in open + 1..=close {
                if i == close || f.is(i, b",") {
                    if depth > MAX {
                        let message =
                            format!("Compound namespaces cannot have a depth more than {MAX}");
                        report.add(i, "TooDeep", message);
                    }
                    depth = 1;
                } else if f.kind(i) == Kind::Ident || f.is(i, b"\\") {
                    depth += f.orig(i).iter().filter(|&&c| c == b'\\').count();
                }
            }
        }
    }
}
