use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{
    Report, ReportOnly, is_arithmetic, is_boolean_operator, is_comparison, is_literal_constant,
};
use crate::token::Kind;

/// Reports a comparison with a value on the left side: "1 === $a".
pub struct DisallowYodaConditionsSniff;

impl ReportOnly for DisallowYodaConditionsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\ControlStructures\DisallowYodaConditionsSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| is_comparison(f, i)) {
            if f.prev_effective(i).is_some_and(|left| is_value(f, left)) {
                let message =
                    "Usage of Yoda conditions is not allowed; switch the expression order";
                report.add(i, "Found", message);
            }
        }
    }
}

/// The expression that ends with the token at end has no variables.
fn is_value(f: &PhpcsFile, end: usize) -> bool {
    let is_array = f.is(end, b"]") && f.partner(end).is_some_and(|open| f.is_short_array(open));
    let is_paren = f.is(end, b")");
    let start = if is_array {
        f.partner(end).filter(|&open| is_static_array(f, open))
    } else {
        // "Foo::NULL" is a name
        let is_constant = is_literal_constant(f, end) && !f.is_member_access(f.prev_effective(end));
        let is_scalar = is_constant || f.kind(end) == Kind::Number || f.is_constant_string(end);
        (is_paren || is_scalar).then_some(end)
    };
    let Some(start) = start else {
        return false;
    };
    let before = f.prev_effective(start).unwrap_or(0);
    if is_arithmetic(f, before) || f.is(before, b".") {
        return false;
    }
    if !is_paren {
        return true;
    }
    let Some(open) = f.partner(end) else {
        return false;
    };
    let owner = f.prev_effective(open);
    if let Some(array) = owner.filter(|&owner| f.is_keyword(owner, b"array")) {
        return is_static_array(f, array);
    }
    !owner.is_some_and(|owner| is_function_name(f, owner))
        && !(open + 1..end).any(|i| f.kind(i) == Kind::Variable)
        && f.next_effective(open + 1) < Some(end)
}

fn is_function_name(f: &PhpcsFile, i: usize) -> bool {
    const WORDS: &[&[u8]] = &[b"exit", b"die", b"eval", b"self", b"parent"];
    f.kind(i) == Kind::Ident
        && !is_literal_constant(f, i)
        && !WORDS
            .iter()
            .any(|word| f.orig(i).eq_ignore_ascii_case(word))
}

/// The array that starts at i has only strings, constants and operators.
fn is_static_array(f: &PhpcsFile, i: usize) -> bool {
    let open = if f.is_keyword(i, b"array") {
        f.next_effective(i + 1).filter(|&open| f.is(open, b"("))
    } else {
        Some(i)
    };
    let Some(open) = open else {
        return true;
    };
    let close = f.partner(open).unwrap_or(0);
    let mut i = open + 1;
    while i < close {
        if let Some(end) = scope_end(f, i) {
            i = end;
        } else if !is_static(f, i) {
            return false;
        }
        i += 1;
    }
    true
}

/// The end of the heredoc or body that starts at i.
fn scope_end(f: &PhpcsFile, i: usize) -> Option<usize> {
    if f.toks[i].heredoc {
        return f.next(i, |j| !f.toks[j].heredoc).map(|next| next - 1);
    }
    if f.is(i, b"{") && f.brace_owner(i).is_none() {
        return None;
    }
    f.scope_closer(i)
}

fn is_static(f: &PhpcsFile, i: usize) -> bool {
    let is_static_operator = |v: &[u8]| {
        matches!(
            v,
            b"=" | b"&="
                | b"|="
                | b".="
                | b"/="
                | b"-="
                | b"**="
                | b"%="
                | b"*="
                | b"+="
                | b"^="
                | b"=>"
                | b"<<="
                | b">>="
                | b"??="
                | b"??"
                | b"&"
                | b"|"
                | b"^"
                | b"<<"
                | b">>"
                | b"&&"
                | b"||"
                | b"{"
                | b"}"
                | b"("
                | b")"
                | b","
        ) || v.len() > 2 && v.starts_with(b"(") && v.ends_with(b")")
    };
    match f.kind(i) {
        Kind::Whitespace | Kind::Comment | Kind::DocComment | Kind::InlineHtml => true,
        Kind::String => !f.toks[i].heredoc,
        Kind::Ident => is_literal_constant(f, i),
        Kind::Keyword => is_boolean_operator(f, i),
        Kind::Punct if f.is(i, b"[") => !f.is_short_array(i),
        Kind::Punct if f.is(i, b"]") => !f.partner(i).is_some_and(|open| f.is_short_array(open)),
        Kind::Punct => is_comparison(f, i) || is_arithmetic(f, i) || is_static_operator(f.orig(i)),
        _ => false,
    }
}
