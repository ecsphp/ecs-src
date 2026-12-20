use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::phpcs_scope::is_inline_then;

/// Reports a new object that is not assigned, returned or thrown.
pub struct ObjectInstantiationSniff;

impl ReportOnly for ObjectInstantiationSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Objects\ObjectInstantiationSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.is_keyword(i, b"new")) {
            let prev = f.prev(i, |j| !f.is_empty(j) && !f.is(j, b"&")).unwrap_or(0);
            let is_in_ternary = f.is(prev, b"??")
                || is_inline_then(f, prev)
                || f.scopes().codes[prev] == "inline_else";
            if !keeps_object(f, prev) && !(is_in_ternary && is_statement_kept(f, prev)) {
                report.add(
                    i,
                    "NotAssigned",
                    "New objects must be assigned to a variable",
                );
            }
        }
    }
}

fn keeps_object(f: &PhpcsFile, i: usize) -> bool {
    f.is_any(i, &[b"=", b"??=", b"=>"]) || f.is_any_keyword(i, &[b"throw", b"return"])
}

/// An assignment, "return" or "throw" is before end in the statement.
fn is_statement_kept(f: &PhpcsFile, end: usize) -> bool {
    let mut i = end;
    while i > 0 {
        i -= 1;
        if keeps_object(f, i) {
            return true;
        }
        let scope = f.scopes().scopes[i];
        if scope.closer == Some(i)
            && let Some(open) = scope.opener
        {
            i = open;
        } else if f.is_any(i, &[b"]", b")"]) {
            i = f.partner(i).unwrap_or(i);
        } else if f.is(i, b";") {
            return false;
        }
    }
    false
}
