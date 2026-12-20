use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, text};
use crate::token::Kind;

/// Reports each "global $a;".
pub struct GlobalKeywordSniff;

impl ReportOnly for GlobalKeywordSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\GlobalKeywordSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.is_keyword(i, b"global") && !is_name(f, i)) {
            let variable = f.next(i + 1, |j| f.kind(j) == Kind::Variable && f.orig(j) != b"$");
            let name = text(f, variable.unwrap_or(0)).trim_end().replace('$', "");
            let message = format!(
                "Use of the \"global\" keyword is forbidden; use \"$GLOBALS['{name}']\" instead"
            );
            report.add(i, "NotAllowed", message);
        }
    }
}

/// The "global" is the name of a class, case, argument or the like.
fn is_name(f: &PhpcsFile, i: usize) -> bool {
    const BEFORE_NAMES: &[&[u8]] = &[
        b"class",
        b"interface",
        b"trait",
        b"enum",
        b"case",
        b"extends",
        b"implements",
        b"new",
        b"use",
        b"namespace",
        b"goto",
    ];
    let Some(prev) = f.prev_effective(i) else {
        return false;
    };
    f.is(f.next_effective(i + 1), b":")
        || f.is_any_keyword(prev, BEFORE_NAMES)
        || f.kind(prev) == Kind::AttributeStart
        || f.is(prev, b"&") && f.is_keyword(f.prev_effective(prev), b"function")
}
