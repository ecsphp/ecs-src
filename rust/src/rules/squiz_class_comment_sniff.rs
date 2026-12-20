use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_report::{Report, ReportOnly, declaration_name, declares_class_like};
use crate::token::Kind;

/// Reports a class without a doc comment right above it.
pub struct SquizClassCommentSniff;

impl ReportOnly for SquizClassCommentSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\ClassCommentSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let is_class = |i: usize| f.is_keyword(i, b"class") && declares_class_like(f, i);
        for i in (0..f.len()).filter(|&i| is_class(i)) {
            let mut last = None;
            let mut end = i;
            while end > 0 {
                end -= 1;
                if f.is_space(end) || f.is_any_keyword(end, &[b"abstract", b"final", b"readonly"]) {
                    continue;
                }
                last = last.or(Some(end));
                match f.partner(end) {
                    Some(open) if f.kind(end) == Kind::AttributeEnd => end = open,
                    _ => break,
                }
            }
            if f.doc(end) == Some(DocPart::Close) {
                if last.is_some_and(|last| f.line(last) + 1 != f.line(i)) {
                    let message = "There must be no blank lines after the class comment";
                    report.add(end, "SpacingAfter", message);
                }
            } else if f.is_plain_comment(end) {
                let message = "You must use \"/**\" style comments for a class comment";
                report.add(i, "WrongStyle", message);
            } else {
                let name = declaration_name(f, i).unwrap_or_default();
                report.add(
                    i,
                    "Missing",
                    format!("Missing doc comment for class {name}"),
                );
            }
        }
    }
}
