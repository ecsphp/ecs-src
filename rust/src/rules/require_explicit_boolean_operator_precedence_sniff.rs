use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_boolean_operator, prev_in_statement};
use crate::phpcs_scope::is_inline_then;

/// Reports different boolean operators without parentheses: "$a && $b || $c".
pub struct RequireExplicitBooleanOperatorPrecedenceSniff;

impl ReportOnly for RequireExplicitBooleanOperatorPrecedenceSniff {
    const NAME: &'static str = r"PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\RequireExplicitBooleanOperatorPrecedenceSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| is_boolean_operator(f, i)) {
            let start = f.scopes().start_of_statement(f, i);
            let before = prev_in_statement(f, i, |j| operator(f, j).is_some());
            let before = before.filter(|&j| j >= start && is_boolean_operator(f, j));
            if before.is_some_and(|before| operator(f, before) != operator(f, i)) {
                let message = "Mixing different binary boolean operators within an expression without using parentheses to clarify precedence is not allowed.";
                report.add(i, "MissingParentheses", message);
            }
        }
    }
}

/// The boolean operator in lower case, or the parts of a ternary.
fn operator(f: &PhpcsFile, i: usize) -> Option<Vec<u8>> {
    let is_ternary = is_inline_then(f, i) || f.is(i, b"?:") || f.scopes().codes[i] == "inline_else";
    (is_ternary || is_boolean_operator(f, i)).then(|| f.orig(i).to_ascii_lowercase())
}
