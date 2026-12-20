use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, is_literal_constant, is_plain_name, text};
use crate::phpcs_scope::is_inline_then;
use crate::token::Kind;

/// Reports "==", "!=" and "!", and conditions without a comparison.
pub struct ComparisonOperatorUsageSniff;

impl ReportOnly for ComparisonOperatorUsageSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Operators\ComparisonOperatorUsageSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in 0..f.len() {
            if let Some((start, end)) = condition(f, i) {
                check_condition(f, report, i, start, end);
            }
        }
    }
}

/// The first and last token of the condition of the keyword or "?" at i.
fn condition(f: &PhpcsFile, i: usize) -> Option<(usize, usize)> {
    if is_inline_then(f, i) {
        let end = f.prev_effective(i)?;
        if f.is(end, b")") {
            return Some((f.partner(end)?, end));
        }
        let scopes = &f.scopes().scopes;
        let before = f.prev(end, |j| {
            f.is(j, b";")
                || f.kind(j) == Kind::OpenTag
                || f.is(j, b"}") && scopes[j].opener.is_some()
                || f.is(j, b"{") && scopes[j].closer.is_some()
                || f.is(j, b"(") && f.partner(j) >= Some(i)
        });
        return Some((f.next_effective(before.map_or(0, |j| j + 1))?, end));
    }
    if !f.is_any_keyword(i, &[b"if", b"elseif", b"while", b"for"]) {
        return None;
    }
    let close = f.scopes().paren_closer(i)?;
    let open = f.partner(close)?;
    if !f.is_keyword(i, b"for") {
        return Some((open, close));
    }
    let mut semicolons = (open..close).filter(|&j| f.is(j, b";"));
    Some((semicolons.next()?, semicolons.next()?))
}

fn check_condition(f: &PhpcsFile, report: &mut Report, at: usize, start: usize, end: usize) {
    const COMPARISONS: &[&[u8]] = &[b"===", b"!==", b"<", b">", b">=", b"<="];
    const IMPLICIT: &str = "Implicit true comparisons prohibited; use === TRUE instead";
    let (mut required, mut found, mut booleans) = (0, 0, 0);
    let mut last = start;
    let mut i = start;
    while i <= end {
        if let Some(other) = replacement(f, i) {
            let operator = text(f, i);
            let message = format!("Operator {operator} prohibited; use {other} instead");
            report.add(i, "NotAllowed", message);
            found += 1;
        } else if f.is_any(i, COMPARISONS) || f.is_keyword(i, b"instanceof") {
            found += 1;
        }
        if f.is(i, b"(")
            && calls(f, last)
            && let Some(close) = f.partner(i)
        {
            last = close;
            i = close + 1;
            continue;
        }
        if is_literal_constant(f, i) && !is_plain_name(f, i) && !is_null(f, i) {
            booleans += 1;
        }
        if f.is_any(i, &[b"&&", b"||"]) {
            required += 1;
            found = required.min(found);
            if found != required {
                report.add(at, "ImplicitTrue", IMPLICIT);
                found += 1;
            }
        }
        if !f.is_empty(i) {
            last = i;
        }
        i += 1;
    }
    required += 1;
    if found < required && required != booleans {
        report.add(at, "ImplicitTrue", IMPLICIT);
    }
}

fn replacement(f: &PhpcsFile, i: usize) -> Option<&'static str> {
    if f.is(i, b"==") {
        Some("===")
    } else if f.is_any(i, &[b"!=", b"<>"]) {
        Some("!==")
    } else {
        f.is(i, b"!").then_some("=== FALSE")
    }
}

fn is_null(f: &PhpcsFile, i: usize) -> bool {
    let name = f.orig(i).strip_prefix(b"\\").unwrap_or(f.orig(i));
    name.eq_ignore_ascii_case(b"null")
}

/// The "(" behind the token at i is that of a call.
fn calls(f: &PhpcsFile, i: usize) -> bool {
    const WORDS: &[&[u8]] = &[
        b"require_once",
        b"require",
        b"include_once",
        b"include",
        b"isset",
        b"unset",
        b"empty",
        b"static",
        b"exit",
        b"die",
        b"eval",
    ];
    if f.kind(i) == Kind::Ident {
        return !is_literal_constant(f, i) || is_plain_name(f, i);
    }
    f.is_any_keyword(i, WORDS)
        || f.is_keyword(i, b"class") && f.is_keyword(f.prev_effective(i), b"new")
}
