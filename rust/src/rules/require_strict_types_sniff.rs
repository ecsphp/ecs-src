use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports a file without "strict_types". ECS drops the warning about a disabled
/// one.
pub struct RequireStrictTypesSniff;

impl ReportOnly for RequireStrictTypesSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\RequireStrictTypesSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let is_open_tag = |i| f.kind(i) == Kind::OpenTag && !f.orig(i).starts_with(b"<?=");
        let Some(open) = f.next(0, is_open_tag) else {
            return;
        };
        if let Some(declare) = f.next(open + 1, |i| f.is_keyword(i, b"declare")) {
            let paren = f.next_effective(declare + 1).filter(|&i| f.is(i, b"("));
            let Some((paren, close)) = paren.and_then(|i| Some((i, f.closer(i)?))) else {
                return;
            };
            let declares = |i: usize| {
                f.orig(i).eq_ignore_ascii_case(b"strict_types")
                    && f.prev_effective(i)
                        .is_some_and(|prev| prev == paren || f.is(prev, b","))
            };
            if (paren + 1..close).any(declares) {
                return;
            }
        }
        let message = "Missing required strict_types declaration";
        report.add(open, "MissingDeclaration", message);
    }
}
