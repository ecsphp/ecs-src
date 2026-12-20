use crate::phpcs_file::{PhpcsFile, ltrim};
use crate::phpcs_report::{Report, ReportOnly, text};

/// Reports each heredoc and nowdoc.
pub struct HeredocSniff;

impl ReportOnly for HeredocSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\HeredocSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.scopes().codes[i] == "start_heredoc") {
            let end = f.next(i, |j| !f.toks[j].heredoc).unwrap_or(f.len()) - 1;
            let start = text(f, i);
            let start = start.trim();
            let label = start
                .trim_start_matches(['b', 'B'])
                .trim_start_matches("<<<")
                .trim();
            let label = label.trim_matches(['\'', '"']);
            if end == i || ltrim(f.orig(end)) != label.as_bytes() {
                continue;
            }
            let (kind, code) = if start.contains('\'') {
                ("nowdoc", "NowdocNotAllowed")
            } else {
                ("heredoc", "HeredocNotAllowed")
            };
            let message = format!(
                "Use of {kind} syntax ({start}) is not allowed; use standard strings or inline HTML instead"
            );
            report.add(i, code, message);
        }
    }
}
