use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, paren_owner, parens, prev_in_statement};
use crate::phpcs_scope::is_inline_then;
use crate::token::Kind;

/// Reports an assignment that does not start the line: "$a = $b = 1".
pub struct DisallowMultipleAssignmentsSniff;

impl ReportOnly for DisallowMultipleAssignmentsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\DisallowMultipleAssignmentsSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.is(i, b"=")) {
            let owner_is = |words: &[&[u8]]| {
                parens(f, i).any(|open| f.is_any_keyword(paren_owner(f, open), words))
            };
            let conditions = f.scopes().conditions(i);
            let is_property = conditions
                .last()
                .is_some_and(|&owner| f.is_class_like(owner));
            if is_parameter(f, i) || owner_is(&[b"while"]) || is_property {
                continue;
            }
            let Some(target) = target(f, i) else {
                continue;
            };
            if starts_code(f, target) {
                continue;
            }
            let code = if owner_is(&[b"if", b"elseif", b"switch", b"for", b"match"]) {
                "FoundInControlStructure"
            } else {
                "Found"
            };
            report.add(
                i,
                code,
                "Assignments must be the first block of code on a line",
            );
        }
    }
}

/// The "=" is in the parameters of a function, or of one that cannot be read.
fn is_parameter(f: &PhpcsFile, i: usize) -> bool {
    let is_function = |j: usize| f.is_any_keyword(j, &[b"function", b"fn"]);
    let Some(function) = prev_in_statement(f, i, is_function) else {
        return false;
    };
    let is_name = |j: usize| {
        f.is_empty(j)
            || f.is(j, b"&")
            || matches!(f.kind(j), Kind::Ident | Kind::Keyword) && !f.is_keyword(j, b"use")
    };
    let open = f
        .next(function + 1, |j| !is_name(j))
        .filter(|&open| f.is(open, b"("));
    match open.and_then(|open| Some((open, f.closer(open)?))) {
        Some((open, close)) => open < i && i < close,
        None => true,
    }
}

/// The variable that the "=" at i assigns to.
fn target(f: &PhpcsFile, i: usize) -> Option<usize> {
    let mut j = i;
    while j > 0 {
        j -= 1;
        if f.is_any(j, &[b";", b"{"]) || f.kind(j) == Kind::CloseTag {
            return None;
        }
        if f.is_any(j, &[b")", b"]", b"}"]) {
            j = f.partner(j).unwrap_or(j);
        } else if f.kind(j) == Kind::Variable {
            match f.prev_effective(j).filter(|&prev| f.is(prev, b"->")) {
                Some(arrow) => j = arrow,
                None => return Some(j).filter(|&j| j > 0),
            }
        }
    }
    None
}

/// Nothing but a class name or the like is before the variable in its statement.
fn starts_code(f: &PhpcsFile, variable: usize) -> bool {
    let start = f.scopes().start_of_statement(f, variable);
    let is_name = |j: usize| {
        f.is_empty(j)
            || f.kind(j) == Kind::Ident
            || f.is_any(j, &[b"::", b"@", b"$"])
            || f.is_keyword(j, b"static")
            || f.kind(j) == Kind::Variable && f.orig(j) == b"$"
    };
    let mut before = f.prev(variable, |j| !is_name(j)).unwrap_or(0);
    let opens = f.is(before, b"(") || f.is(before, b"[") && !f.is_short_array(before);
    if before < start && !opens {
        before = start;
    }
    let is_for = f.is(before, b"(") && f.is_keyword(paren_owner(f, before), b"for");
    is_for
        || matches!(f.kind(before), Kind::Variable | Kind::OpenTag)
        || is_inline_then(f, before)
        || f.scopes().codes[before] == "inline_else"
        || f.is_any(before, &[b";", b")"])
        || is_name(before)
}
