use crate::phpcs_file::{DocPart, PhpcsFile, find};
use crate::phpcs_pear_docs::report_tags;
use crate::phpcs_report::{Report, ReportOnly, declares_class_like};
use crate::token::Kind;

/// Reports a file without a doc comment, or one without the tags of PEAR.
pub struct PearFileCommentSniff;

impl ReportOnly for PearFileCommentSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\FileCommentSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let is_open_tag = |i: usize| f.kind(i) == Kind::OpenTag && f.orig(i) != b"<?=";
        let Some(open_tag) = f.next(0, is_open_tag) else {
            return;
        };
        let mut start = f.next_non_space(open_tag + 1);
        if let Some(declare) = start.filter(|&i| f.is_keyword(i, b"declare")) {
            let end = f.next(declare + 1, |i| f.is(i, b";"));
            start = f.next_non_space(end.map_or(0, |end| end + 1));
        }
        let is_vim_line = |i: &usize| f.is_plain_comment(*i) && find(f.orig(*i), b"vim:").is_some();
        if let Some(line) = start.filter(is_vim_line) {
            start = f.next_non_space(line + 1);
        }
        let next = (open_tag + 1).min(f.len() - 1);
        match start {
            Some(i) if f.kind(i) == Kind::CloseTag => {}
            Some(i) if f.is_plain_comment(i) => {
                let message = "You must use \"/**\" style comments for a file comment";
                report.add(next, "WrongStyle", message);
            }
            Some(open) if f.doc(open) == Some(DocPart::Open) => {
                let close = f.next(open, |i| f.doc(i) == Some(DocPart::Close));
                let close = close.unwrap_or(f.len() - 1);
                if is_of_code(f, close) {
                    report.add(open_tag, "Missing", "Missing file doc comment");
                } else {
                    report_tags(f, report, open, close, "file");
                }
            }
            _ => report.add(next, "Missing", "Missing file doc comment"),
        }
    }
}

/// The doc comment is that of the class, function or constant behind it.
fn is_of_code(f: &PhpcsFile, close: usize) -> bool {
    const KEYWORDS: &[&[u8]] = &[
        b"class",
        b"interface",
        b"trait",
        b"function",
        b"public",
        b"private",
        b"protected",
        b"final",
        b"static",
        b"abstract",
        b"readonly",
        b"const",
    ];
    let mut next = f.next_non_space(close + 1);
    while let Some(end) = next
        .filter(|&i| f.kind(i) == Kind::AttributeStart)
        .and_then(|i| f.closer(i))
    {
        next = f.next_non_space(end + 1);
    }
    next.is_some_and(|i| f.is_any_keyword(i, KEYWORDS) || declares_class_like(f, i))
}
