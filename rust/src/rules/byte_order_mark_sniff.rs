use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports a byte order mark at the start of the file.
pub struct ByteOrderMarkSniff;

impl ReportOnly for ByteOrderMarkSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\ByteOrderMarkSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        const MARKS: &[(&str, &[u8])] = &[
            ("UTF-8", b"\xef\xbb\xbf"),
            ("UTF-16 (BE)", b"\xfe\xff"),
            ("UTF-16 (LE)", b"\xff\xfe"),
        ];
        if f.len() == 0 || f.kind(0) != Kind::InlineHtml {
            return;
        }
        if let Some((name, _)) = MARKS.iter().find(|(_, mark)| f.orig(0).starts_with(mark)) {
            let message =
                format!("File contains {name} byte order mark, which may corrupt your application");
            report.add(0, "Found", message);
        }
    }
}
