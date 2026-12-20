use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_plain_name, text};

/// Reports count(), sizeof() and strlen() in the condition of a loop.
pub struct DisallowSizeFunctionsInLoopsSniff;

impl ReportOnly for DisallowSizeFunctionsInLoopsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DisallowSizeFunctionsInLoopsSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.is_any_keyword(i, &[b"while", b"for"])) {
            let Some(close) = f.scopes().paren_closer(i) else {
                continue;
            };
            let (mut start, mut end) = (f.partner(close).unwrap_or(close), close);
            if f.is_keyword(i, b"for") {
                start = f.next(start, |j| f.is(j, b";")).unwrap_or(close);
                end = f.prev(close, |j| f.is(j, b";")).unwrap_or(0);
            }
            for j in start + 1..end {
                let name = f.orig(j).strip_prefix(b"\\").unwrap_or(f.orig(j));
                if matches!(name, b"sizeof" | b"strlen" | b"count")
                    && is_plain_name(f, j)
                    && !f.is_any(j - 1, &[b"->", b"?->"])
                {
                    let name = text(f, j);
                    let message = format!(
                        "The use of {name}() inside a loop condition is not allowed; assign the return value to a variable and use the variable in the loop condition instead"
                    );
                    report.add(j, "Found", message);
                }
            }
        }
    }
}
