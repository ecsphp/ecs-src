use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::sniff_options::{flag, int};
use crate::token::Kind;

/// Reports lines with more than 100 characters.
#[derive(Clone, Copy)]
pub struct LineLengthSniff {
    pub line_limit: i64,
    pub absolute_line_limit: i64,
    pub ignore_comments: bool,
}

impl Default for LineLengthSniff {
    fn default() -> Self {
        Self {
            line_limit: 80,
            absolute_line_limit: 100,
            ignore_comments: false,
        }
    }
}

impl ReportOnly for LineLengthSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let is_open_tag = |i| f.kind(i) == Kind::OpenTag && !f.orig(i).starts_with(b"<?=");
        if f.next(0, is_open_tag).is_none() {
            return;
        }
        for i in 1..=f.len() {
            if i == f.len() || f.column(i) == 1 {
                self.check_line(f, report, i - 1);
            }
        }
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            line_limit: int(options, "lineLimit", self.line_limit),
            absolute_line_limit: int(options, "absoluteLineLimit", self.absolute_line_limit),
            ignore_comments: flag(options, "ignoreComments", self.ignore_comments),
        }))
    }
}

impl LineLengthSniff {
    /// Checks the line that ends with the token at last.
    fn check_line(&self, f: &PhpcsFile, report: &mut Report, last: usize) {
        let limit = self.line_limit;
        let hard_limit = self.absolute_line_limit;
        if f.column(last) == 1 && f.length(last) == 0 {
            return;
        }
        let is_break = f.column(last) != 1 && f.content(last) == f.eol && last > 0;
        let i = if is_break { last - 1 } else { last };
        let is_comment = matches!(f.kind(i), Kind::Comment | Kind::DocComment);
        let prev = f.prev_effective(i).unwrap_or(0);
        let is_only_comment = is_comment && f.line(i) != f.line(prev);
        if is_only_comment && f.kind(i) == Kind::Comment && f.is_annotation(i) {
            return;
        }
        let mut length = (f.column(i) + f.length(i) - 1) as i64;
        if self.ignore_comments && is_comment {
            if is_only_comment {
                return;
            }
            length -= f.length(i) as i64;
        }
        if is_only_comment && length > limit {
            // a comment without a place to break it, like a long URL, can stay
            let content = f.content(i);
            let is_indent = |c: &&u8| matches!(c, b'/' | b'#' | b'\t' | b' ');
            let indent = f.column(i) - 1 + content.iter().take_while(is_indent).count();
            let space = content.iter().rposition(|&c| c == b' ');
            let word = f
                .length(i)
                .saturating_sub(space.map_or(0, |space| space + 1));
            if (word + indent) as i64 > limit {
                return;
            }
        }
        if hard_limit > 0 && length > hard_limit {
            let message = format!(
                "Line exceeds maximum limit of {hard_limit} characters; contains {length} characters"
            );
            report.add(i, "MaxExceeded", message);
        }
    }
}
