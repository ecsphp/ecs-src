use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_boolean_operator};
use crate::token::Kind;

/// Reports an assignment to a variable in a condition: "if ($a = 1)".
pub struct AssignmentInConditionSniff;

impl ReportOnly for AssignmentInConditionSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\AssignmentInConditionSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in 0..f.len() {
            let Some((mut start, end)) = condition(f, i) else {
                continue;
            };
            while let Some(assign) = (start + 1..end).find(|&j| is_assignment(f, j)) {
                let starts = |j: &usize| is_boolean_operator(f, *j) || f.is_any(*j, &[b";", b"("]);
                let left = (start..assign).rev().find(starts).unwrap_or(start);
                let is_target =
                    |j: &usize| f.kind(*j) == Kind::Variable || f.is_any(*j, &[b"]", b")"]);
                let target = (left + 1..assign).rev().find(is_target);
                if target.is_some_and(|target| !f.is(target, b")")) {
                    let message = "Variable assignment found within a condition. Did you mean to do a comparison ?";
                    report.add(assign, "Found", message);
                }
                start = assign;
            }
        }
    }
}

/// What encloses the condition of the keyword at i.
fn condition(f: &PhpcsFile, i: usize) -> Option<(usize, usize)> {
    let scopes = f.scopes();
    let code = scopes.codes[i];
    if code == "case" {
        return Some((i, scopes.scopes[i].opener?));
    }
    if !matches!(code, "if" | "elseif" | "for" | "switch" | "match") {
        return None;
    }
    let close = scopes.paren_closer(i)?;
    let open = f.partner(close)?;
    if code != "for" {
        return Some((open, close));
    }
    let mut semicolons = (open + 1..close).filter(|&j| f.is(j, b";"));
    Some((semicolons.next()?, semicolons.next()?))
}

fn is_assignment(f: &PhpcsFile, i: usize) -> bool {
    const OPERATORS: &[&[u8]] = &[
        b"=", b"&=", b"|=", b".=", b"/=", b"-=", b"**=", b"%=", b"*=", b"+=", b"^=", b"<<=",
        b">>=", b"??=",
    ];
    f.is_any(i, OPERATORS)
}
