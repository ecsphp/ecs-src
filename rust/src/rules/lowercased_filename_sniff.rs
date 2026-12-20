use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, file_name};
use crate::token::Kind;

/// Reports capital letters in the name of the file.
pub struct LowercasedFilenameSniff;

impl ReportOnly for LowercasedFilenameSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LowercasedFilenameSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let Some(open) = f.next(0, |i| f.kind(i) == Kind::OpenTag) else {
            return;
        };
        let name = file_name(report.path);
        let expected = name.to_ascii_lowercase();
        if name != expected {
            let message =
                format!("Filename \"{name}\" doesn't match the expected filename \"{expected}\"");
            report.add(open, "NotFound", message);
        }
    }
}
