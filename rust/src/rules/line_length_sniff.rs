use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports lines with more than 100 characters.
pub struct LineLengthSniff;

impl ReportOnly for LineLengthSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineLengthSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        // the sniff runs from the first T_OPEN_TAG, which "<?=" is not
        let is_open_tag = |i: usize| f.kind(i) == Kind::OpenTag && f.orig(i) != b"<?=";
        if !(0..f.len()).any(is_open_tag) {
            return;
        }
        for i in 1..=f.len() {
            if i == f.len() || f.column(i) == 1 {
                check_line(f, report, i - 1);
            }
        }
    }
}

/// Checks the line that ends with the token at last.
fn check_line(f: &PhpcsFile, report: &mut Report, last: usize) {
    const LIMIT: usize = 80;
    const HARD_LIMIT: usize = 100;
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
    let length = f.column(i) + f.length(i) - 1;
    if is_only_comment && length > LIMIT {
        // a comment without a place to break it, like a long URL, can stay
        let content = f.content(i);
        let is_indent = |c: &&u8| matches!(c, b'/' | b'#' | b'\t' | b' ');
        let indent = f.column(i) - 1 + content.iter().take_while(is_indent).count();
        let space = content.iter().rposition(|&c| c == b' ');
        let word = f
            .length(i)
            .saturating_sub(space.map_or(0, |space| space + 1));
        if word + indent > LIMIT {
            return;
        }
    }
    if length > HARD_LIMIT {
        let message = format!(
            "Line exceeds maximum limit of {HARD_LIMIT} characters; contains {length} characters"
        );
        report.add(i, "MaxExceeded", message);
    }
}
