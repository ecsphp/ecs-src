use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports text outside of the PHP tags, except for a shebang.
pub struct InlineHtmlSniff;

impl ReportOnly for InlineHtmlSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\InlineHTMLSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let marks: [&[u8]; 3] = [b"\xef\xbb\xbf", b"\xfe\xff", b"\xff\xfe"];
        if f.len() == 0 || marks.contains(&f.orig(0)) {
            return;
        }
        let is_text = |i: usize| f.kind(i) == Kind::InlineHtml && !f.orig(i).starts_with(b"#!");
        if let Some(i) = f.next(0, is_text) {
            report.add(i, "Found", "PHP files must only contain PHP code");
        }
    }
}
