use std::path::Path;

use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports a file that can be executed.
pub struct ExecutableFileSniff;

impl ReportOnly for ExecutableFileSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\ExecutableFileSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        if f.next(0, |i| f.kind(i) == Kind::OpenTag).is_none() {
            return;
        }
        let mode = mode(report.path);
        if mode & 0o111 != 0 {
            let message = format!(
                "A PHP file should not be executable; found file permissions set to {mode:04o}"
            );
            report.add_on_line(1, "Executable", message);
        }
    }
}

#[cfg(unix)]
fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).map_or(0, |data| data.permissions().mode() & 0o7777)
}

#[cfg(not(unix))]
fn mode(_: &Path) -> u32 {
    0
}
