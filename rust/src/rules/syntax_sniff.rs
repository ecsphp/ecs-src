use std::io::Write;
use std::process::{Command, Stdio};

use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports the syntax error that "php -l" finds. Needs php on the PATH.
pub struct SyntaxSniff;

impl ReportOnly for SyntaxSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\SyntaxSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        if f.next(0, |i| f.kind(i) == Kind::OpenTag).is_none() {
            return;
        }
        let Some(output) = lint(&f.src) else {
            return;
        };
        if let Some((message, line)) = output.lines().find_map(error) {
            report.add_on_line(line, "PHPSyntax", format!("PHP syntax error: {message}"));
        }
    }
}

fn lint(src: &[u8]) -> Option<String> {
    let mut php = Command::new("php")
        .args([
            "-l",
            "-d",
            "display_errors=1",
            "-d",
            "error_prepend_string=",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    // php can stop before it has read everything
    let _ = php.stdin.take()?.write_all(src);
    let output = php.wait_with_output().ok()?;
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// "PHP Parse error: <message> in <file> on line <number>"
fn error(output: &str) -> Option<(&str, usize)> {
    let (rest, line) = output.rsplit_once(" on line ")?;
    let (rest, _) = rest.rsplit_once(" in ")?;
    let (_, message) = rest.rsplit_once("error:")?;
    Some((message.trim(), line.trim().parse().ok()?))
}
