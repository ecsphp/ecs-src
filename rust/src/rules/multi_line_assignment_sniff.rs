use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::sniff_options::int;

/// Reports an assignment on two lines without the "=" at the start of the second one.
#[derive(Clone, Copy)]
pub struct MultiLineAssignmentSniff {
    pub indent: i64,
}

impl Default for MultiLineAssignmentSniff {
    fn default() -> Self {
        Self { indent: 4 }
    }
}

impl ReportOnly for MultiLineAssignmentSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Formatting\MultiLineAssignmentSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.is(i, b"=")) {
            let Some(next) = f.next_non_space(i + 1) else {
                continue;
            };
            if f.line(next) != f.line(i) {
                let message = "Multi-line assignments must have the equal sign on the second line";
                report.add(i, "EqualSignLine", message);
                continue;
            }
            let Some(prev) = f
                .prev_non_space(i)
                .filter(|&prev| f.line(prev) != f.line(i))
            else {
                continue;
            };
            let first = f.first_on_line(prev);
            let indent = if f.is_space(first) {
                f.length(first)
            } else {
                0
            };
            let expected = indent as i64 + self.indent;
            let found = f.prev(i, |j| f.is_space(j)).map_or(0, |j| f.length(j));
            if found as i64 != expected {
                let message = format!(
                    "Multi-line assignment not indented correctly; expected {expected} spaces but found {found}"
                );
                report.add(i, "Indent", message);
            }
        }
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            indent: int(options, "indent", self.indent),
        }))
    }
}
