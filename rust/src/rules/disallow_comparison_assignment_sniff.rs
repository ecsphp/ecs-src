use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_boolean_operator, is_plain_name};
use crate::phpcs_scope::is_inline_then;
use crate::token::Kind;

/// Reports a variable that gets the result of a comparison, ternary or boolean operation.
pub struct DisallowComparisonAssignmentSniff;

impl ReportOnly for DisallowComparisonAssignmentSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DisallowComparisonAssignmentSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.is(i, b"=")) {
            if is_default_value(f, i) || assigns_call(f, i) {
                continue;
            }
            for j in i + 1..f.scopes().end_of_statement(f, i) {
                if f.is_any(j, COMPARISONS) || is_inline_then(f, j) {
                    let message = "The value of a comparison must not be assigned to a variable";
                    report.add(i, "AssignedComparison", message);
                    break;
                }
                if is_boolean_operator(f, j) || f.is(j, b"!") {
                    let message =
                        "The value of a boolean operation must not be assigned to a variable";
                    report.add(i, "AssignedBool", message);
                    break;
                }
            }
        }
    }
}

const COMPARISONS: &[&[u8]] = &[
    b"==", b"!=", b"<>", b"===", b"!==", b"<=", b">=", b"<", b">", b"<=>",
];

/// The "=" at i is in the parameters of a function.
fn is_default_value(f: &PhpcsFile, i: usize) -> bool {
    let scopes = f.scopes();
    let mut j = i;
    while j > 0 {
        j -= 1;
        if f.is_keyword(j, b"function") && !f.is_closure(j) {
            let close = scopes.paren_closer(j);
            let open = close.and_then(|close| f.partner(close));
            return open < Some(i) && Some(i) < close;
        }
        let scope = scopes.scopes[j];
        if scope.closer == Some(j)
            && let Some(open) = scope.opener
        {
            j = open;
        } else if f.is_any(j, &[b"]", b"}", b")"]) {
            j = f.partner(j).unwrap_or(j);
        } else if f.is(j, b";") {
            return false;
        }
    }
    false
}

/// An array, a "match", a closure or a call follows.
fn assigns_call(f: &PhpcsFile, i: usize) -> bool {
    if f.is_any_keyword(f.next_effective(i + 1), &[b"array", b"match"]) {
        return true;
    }
    let is_path = |j: usize| {
        is_plain_name(f, j)
            || f.is_any(j, &[b"->", b"?->"])
            || matches!(f.kind(j), Kind::Variable | Kind::Whitespace)
    };
    f.next(i + 1, |j| !is_path(j)).is_some_and(|next| {
        f.is_keyword(next, b"function") && f.is_closure(next)
            || f.is(next, b"(") && is_plain_name(f, next - 1)
    })
}
