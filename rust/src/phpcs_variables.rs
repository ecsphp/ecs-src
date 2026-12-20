//! PHP_CodeSniffer's AbstractVariableSniff: tells properties from other variables.

use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::is_camel_caps;
use crate::token::{Kind, split_binary_prefix};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Variable {
    Property(usize),
    Plain(usize),
    /// A line of a string or heredoc with variables.
    InString(usize),
}

/// Every variable, also those in strings. One in a string comes once for each
/// class around.
pub fn variables(f: &PhpcsFile) -> Vec<Variable> {
    let mut found = Vec::new();
    for i in 0..f.len() {
        if f.kind(i) == Kind::Variable && f.orig(i) != b"$" {
            found.push(if is_property(f, i) {
                Variable::Property(i)
            } else {
                Variable::Plain(i)
            });
        } else if f.kind(i) == Kind::String && has_variable(f.orig(i)) && interpolates(f, i) {
            let classes = conditions(f, i).filter(|&c| f.is_class_like(c)).count();
            found.extend(vec![Variable::InString(i); classes.max(1)]);
        }
    }
    found
}

/// The keywords of the bodies around, innermost first.
fn conditions(f: &PhpcsFile, i: usize) -> impl Iterator<Item = usize> + '_ {
    f.around(i)
        .filter(|&open| f.is(open, b"{"))
        .filter_map(|open| f.scope_condition(open))
}

pub fn is_in_class(f: &PhpcsFile, i: usize) -> bool {
    conditions(f, i).any(|c| f.is_class_like(c))
}

fn is_property(f: &PhpcsFile, i: usize) -> bool {
    for condition in conditions(f, i) {
        if f.is_class_like(condition) {
            let mut parens = f.around(i).filter(|&open| f.is(open, b"("));
            return !parens.any(|open| has_parameters(f, open));
        }
        if f.is_keyword(condition, b"function") {
            return false;
        }
    }
    false
}

/// The "(" is that of a function or of the "use" of a closure.
fn has_parameters(f: &PhpcsFile, open: usize) -> bool {
    let skip_amp = |i: Option<usize>| match i {
        Some(amp) if f.is(amp, b"&") => f.prev_effective(amp),
        i => i,
    };
    let prev = f.prev_effective(open);
    if f.is_any_keyword(prev, &[b"use", b"function"]) || f.is_keyword(skip_amp(prev), b"function") {
        return true;
    }
    prev.is_some_and(|name| {
        matches!(f.kind(name), Kind::Ident | Kind::Keyword)
            && f.is_keyword(skip_amp(f.prev_effective(name)), b"function")
    })
}

/// The string is no nowdoc, shell command or one in single quotes.
fn interpolates(f: &PhpcsFile, i: usize) -> bool {
    let is_heredoc = f.toks[i].heredoc;
    let mut start = i;
    while start > 0
        && f.kind(start - 1) == Kind::String
        && f.toks[start - 1].heredoc == is_heredoc
        && f.orig(start - 1).ends_with(b"\n")
    {
        start -= 1;
    }
    let head = split_binary_prefix(f.orig(start)).1;
    if !is_heredoc {
        return head.starts_with(b"\"");
    }
    let label = head.strip_prefix(b"<<<").unwrap_or(head);
    label.iter().find(|c| !matches!(c, b' ' | b'\t')) != Some(&b'\'')
}

/// The text has a "$" without a "\" that a name or "{" and a name follow.
fn has_variable(v: &[u8]) -> bool {
    (0..v.len()).filter(|&i| v[i] == b'$').any(|i| {
        let slashes = v[..i].iter().rev().take_while(|&&c| c == b'\\').count();
        let next = i + 1 + usize::from(v.get(i + 1) == Some(&b'{'));
        let is_name = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
        slashes % 2 == 0 && v.get(next).is_some_and(is_name)
    })
}

/// The variables in the text of a string, without "$". With braces, also "${a}".
pub fn names_in(v: &[u8], with_braces: bool) -> Vec<String> {
    let starts_name = |c: &u8| c.is_ascii_alphabetic() || *c == b'_' || *c >= 0x7f;
    let mut names = Vec::new();
    let mut i = 0;
    while i + 1 < v.len() {
        let is_variable = v[i] != b'\\' && v[i + 1] == b'$';
        i += 1;
        if !is_variable {
            continue;
        }
        let mut start = i + 1;
        if with_braces && v.get(start) == Some(&b'{') {
            start += 1;
        }
        if !v.get(start).is_some_and(starts_name) {
            continue;
        }
        let is_part = |c: &&u8| starts_name(c) || c.is_ascii_digit();
        let end = start + v[start..].iter().take_while(is_part).count();
        names.push(String::from_utf8_lossy(&v[start..end]).into_owned());
        i = end;
    }
    names
}

/// The name of the variable without "$".
pub fn variable_name(f: &PhpcsFile, i: usize) -> String {
    String::from_utf8_lossy(f.orig(i))
        .trim_start_matches('$')
        .to_string()
}

/// The name is one of PHP's own variables.
pub fn is_reserved(name: &str) -> bool {
    matches!(
        name,
        "_SERVER"
            | "_GET"
            | "_POST"
            | "_REQUEST"
            | "_SESSION"
            | "_ENV"
            | "_COOKIE"
            | "_FILES"
            | "GLOBALS"
            | "http_response_header"
            | "HTTP_RAW_POST_DATA"
            | "php_errormsg"
    )
}

pub fn is_well_named(name: &str) -> bool {
    is_reserved(name) || is_camel_caps(name, false)
}

/// The name behind "$a->", unless it is a call.
pub fn accessed_property(f: &PhpcsFile, i: usize) -> Option<usize> {
    let operator = f.next_non_space(i + 1)?;
    if !f.is_any(operator, &[b"->", b"?->"]) {
        return None;
    }
    let property = f.next_non_space(operator + 1)?;
    let is_call = f.is(f.next_non_space(property + 1), b"(");
    (f.kind(property) == Kind::Ident && !is_call).then_some(property)
}

pub struct Visibility {
    /// Capitalized, for a message: "Public", the default.
    pub get: &'static str,
    pub is_given: bool,
    pub has_set: bool,
}

/// The visibility of a property. An enum has none.
pub fn visibility(f: &PhpcsFile, i: usize) -> Option<Visibility> {
    conditions(f, i)
        .next()
        .filter(|&c| f.is_class_like(c) && !f.is_keyword(c, b"enum"))?;
    let starts = |j: usize| f.kind(j) == Kind::AttributeEnd || f.is_any(j, &[b";", b"{", b"}"]);
    let start = f.prev(i, starts).map_or(0, |j| j + 1);
    let mut found = Visibility {
        get: "Public",
        is_given: false,
        has_set: false,
    };
    for j in (start..i).filter(|&j| !f.is_empty(j)) {
        let word = f.orig(j).to_ascii_lowercase();
        let get = match word.as_slice() {
            _ if f.kind(j) != Kind::Keyword => break,
            b"public" => "Public",
            b"protected" => "Protected",
            b"private" => "Private",
            b"public(set)" | b"protected(set)" | b"private(set)" => {
                found.has_set = true;
                continue;
            }
            b"static" | b"var" | b"readonly" | b"final" | b"abstract" => continue,
            _ => break,
        };
        (found.get, found.is_given) = (get, true);
    }
    Some(found)
}
