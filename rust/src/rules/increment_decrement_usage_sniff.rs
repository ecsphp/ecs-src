use crate::lexer::is_integer_literal;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_arithmetic, joined, text};
use crate::token::Kind;

/// Reports "$i += 1", and "++" or "--" in arithmetic or next to a ".".
pub struct IncrementDecrementUsageSniff;

impl ReportOnly for IncrementDecrementUsageSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Operators\IncrementDecrementUsageSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in 0..f.len() {
            if f.is_any(i, &[b"++", b"--"]) {
                check_operator(f, report, i);
            } else if f.is_any(i, &[b"=", b"+=", b"-="]) {
                check_assignment(f, report, i);
            }
        }
    }
}

fn check_operator(f: &PhpcsFile, report: &mut Report, i: usize) {
    let is_access = |i: usize| i > 1 && f.is_any(i - 2, &[b"->", b"?->"]);
    let is_behind =
        i > 0 && (f.kind(i - 1) == Kind::Variable || f.kind(i - 1) == Kind::Ident && is_access(i));
    let start = if is_behind { i - 1 } else { i };
    let Some(next) = f.next_effective(start + 2) else {
        return;
    };
    if is_arithmetic(f, next) {
        let message = "Increment and decrement operators cannot be used in an arithmetic operation";
        report.add(i, "NotAllowed", message);
    } else if let Some(prev) = f.prev_effective(start)
        && (f.is(next, b".") || f.is(prev, b"."))
    {
        let message =
            "Increment and decrement operators must be bracketed when used in string concatenation";
        report.add(i, "NoBrackets", message);
    }
}

fn check_assignment(f: &PhpcsFile, report: &mut Report, i: usize) {
    let Some(assigned) = f.prev_effective(i).filter(|&j| f.kind(j) == Kind::Variable) else {
        return;
    };
    let end = f
        .next(i, |j| f.is_any(j, &[b";", b")", b"]", b"}"]))
        .unwrap_or(f.len());
    let value = || (i + 1..end).filter(|&j| !f.is_empty(j));
    let is_integer = |j: &usize| f.kind(*j) == Kind::Number && is_integer_literal(f.orig(*j));
    let is_variable = |j: &usize| f.kind(*j) == Kind::Variable;
    if value().any(|j| !is_integer(&j) && !is_variable(&j) && !f.is_any(j, &[b"+", b"-", b"("])) {
        return;
    }
    let [number] = value().filter(is_integer).collect::<Vec<_>>()[..] else {
        return;
    };
    let variables: Vec<usize> = value().filter(is_variable).collect();
    let is_increment = if f.is(i, b"=") {
        let [variable] = variables[..] else {
            return;
        };
        let is_operator = |j: &usize| f.is_any(*j, &[b"+", b"-"]);
        let Some(operator) = (variable + 1..end).find(is_operator) else {
            return;
        };
        if f.orig(variable) != f.orig(assigned) {
            return;
        }
        f.is(operator, b"+")
    } else {
        let is_negative = (i..number).any(|j| f.is(j, b"-"));
        if !variables.is_empty() {
            return;
        }
        f.is(i, b"+=") != is_negative
    };
    if f.orig(number) != b"1" {
        return;
    }
    let (kind, operator) = if is_increment {
        ("Increment", "++")
    } else {
        ("Decrement", "--")
    };
    let found = joined(f, assigned..(end + 1).min(f.len()));
    let variable = text(f, assigned);
    let message = format!(
        "{kind} operators should be used where possible; found \"{found}\" but expected \"{operator}{variable}\""
    );
    report.add(i, "Found", message);
}
