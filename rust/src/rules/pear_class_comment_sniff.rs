use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_pear_docs::report_tags;
use crate::phpcs_report::{Report, ReportOnly, declares_class_like, text};
use crate::token::Kind;

/// Reports a class without a doc comment, or one without the tags of PEAR.
pub struct PearClassCommentSniff;

impl ReportOnly for PearClassCommentSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\ClassCommentSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| declares_class_like(f, i)) {
            let kind = text(f, i).to_lowercase();
            match comment_before(f, i) {
                Some(end) if f.doc(end) == Some(DocPart::Close) => {
                    report_tags(f, report, f.doc_opener(end), end, "class");
                }
                Some(end) if f.is_plain_comment(end) => {
                    let message =
                        format!("You must use \"/**\" style comments for a {kind} comment");
                    report.add(i, "WrongStyle", message);
                }
                _ => {
                    let name = f.next_effective(i + 1).map(|name| text(f, name));
                    let name = name.unwrap_or_default();
                    let message = format!("Missing doc comment for {kind} {name}");
                    report.add(i, "Missing", message);
                }
            }
        }
    }
}

/// What is before the modifiers and attributes of the class.
fn comment_before(f: &PhpcsFile, class: usize) -> Option<usize> {
    let is_modifier =
        |i: usize| f.is_any_keyword(i, &[b"abstract", b"final", b"readonly"]) || f.is_space(i);
    let mut end = f.prev(class, |i| !is_modifier(i))?;
    while f.kind(end) == Kind::AttributeEnd
        && let Some(open) = f.partner(end)
    {
        end = f.prev(open, |i| !is_modifier(i))?;
    }
    Some(end)
}
