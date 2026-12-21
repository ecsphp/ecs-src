//! What Slevomat's UnionTypeHintFormat and DNFTypeHintFormat sniffs share.
//! Port of the format helpers of blink's `slevomat_typehints_native.go`.

use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::PhpcsFixer;
use crate::phpcs_names::{Names, content, function_paren, is_property};
use crate::token::Kind;

use super::slevomat_type_hints_shared::{is_type_hint, type_start, without_whitespace};

/// Slevomat's TypeHint: the hint without whitespace and its tokens.
pub struct FormatHint {
    pub hint: String,
    pub nullable: bool,
    pub start: usize,
    pub end: usize,
}

/// The options both sniffs share: "yes", "no" or empty.
#[derive(Clone, Default)]
pub struct Format {
    pub short_nullable: String,
    pub null_position: String,
}

impl Format {
    pub fn from_config(options: &Value) -> Self {
        Format {
            short_nullable: string_option(options, "shortNullable"),
            null_position: string_option(options, "nullPosition"),
        }
    }
}

pub fn bool_option(options: &Value, key: &str, default: bool) -> bool {
    options.get(key).and_then(Value::as_bool).unwrap_or(default)
}

pub fn string_option(options: &Value, key: &str) -> String {
    options
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// What the `\s` of Go's regexp takes.
pub fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\x0c' | b'\r')
}

fn is_only_type_hint(f: &PhpcsFile, n: &Names, i: usize) -> bool {
    is_type_hint(f, n, i) && !n.is_type_operator(i)
}

pub fn is_variable(f: &PhpcsFile, i: usize) -> bool {
    f.kind(i) == Kind::Variable && f.orig(i) != b"$"
}

fn is_null(v: &[u8]) -> bool {
    v.eq_ignore_ascii_case(b"null")
}

/// `(?i)(?:^|\|)null(?:\||$)`: one of the types is null.
fn has_null(hint: &str) -> bool {
    hint.split('|').any(|t| is_null(t.as_bytes()))
}

/// `(?i)(?:^|\|\s*)null(?:\s*\||$)`: one of the types of the raw hint is null.
fn has_null_raw(raw: &[u8]) -> bool {
    let parts: Vec<&[u8]> = raw.split(|&c| c == b'|').collect();
    let last = parts.len() - 1;
    parts.iter().enumerate().any(|(n, t)| {
        let t = if n > 0 { trim_start_ws(t) } else { t };
        let rest_is_space = n < last && t[4.min(t.len())..].iter().all(|&c| is_ws(c));
        t.len() >= 4 && is_null(&t[..4]) && (t.len() == 4 || rest_is_space)
    })
}

fn trim_start_ws(v: &[u8]) -> &[u8] {
    let n = v.iter().take_while(|&&c| is_ws(c)).count();
    &v[n..]
}

/// The "function" of "use function" or of a use group, which PHP_CodeSniffer
/// tokenizes as T_STRING.
fn is_use_import_keyword(f: &PhpcsFile, i: usize) -> bool {
    if f.is_keyword(f.prev_effective(i), b"use") {
        return true;
    }
    let Some(open) = f.around(i).next().filter(|&open| f.is(open, b"{")) else {
        return false;
    };
    f.prev_effective(open)
        .is_some_and(|p| f.orig(p).ends_with(b"\\"))
}

/// T_FUNCTION, T_CLOSURE and T_FN.
pub fn is_function_token(f: &PhpcsFile, i: usize) -> bool {
    if f.is_keyword(i, b"function") {
        return !is_use_import_keyword(f, i);
    }
    f.is_keyword(i, b"fn") && function_paren(f, i).is_some()
}

/// The ")" of a DNF type group, not of an arrow function's parameters.
fn is_type_paren(f: &PhpcsFile, close: usize) -> bool {
    let Some(open) = f.partner(close) else {
        return false;
    };
    let p = f.prev_effective(open);
    f.is(p, b"|") || f.is(p, b":")
}

/// The "fn" of the arrow function whose "=>" is at arrow.
fn fn_of_arrow(f: &PhpcsFile, arrow: usize) -> Option<usize> {
    let mut j = f.prev_effective(arrow);
    if !f.is(j, b")") || j.is_some_and(|j| is_type_paren(f, j)) {
        // a return type sits between ")" and "=>"
        while let Some(at) = j.filter(|&at| !f.is(at, b":")) {
            let is_type_part = match f.kind(at) {
                Kind::Ident => true,
                Kind::Keyword => !f.is_keyword(at, b"fn"),
                Kind::Punct => f.is_any(at, &[b"?", b"|", b"&", b"\\"]),
                _ => false,
            };
            let next = match is_type_part {
                true => at,
                false => f.partner(at).filter(|_| f.is(at, b")"))?,
            };
            j = f.prev_effective(next);
        }
        j = f.prev_effective(j?);
    }
    let open = j.filter(|&j| f.is(j, b")")).and_then(|j| f.partner(j))?;
    let mut function = f.prev_effective(open);
    if f.is(function, b"&") {
        function = function.and_then(|p| f.prev_effective(p));
    }
    function.filter(|&p| f.is_keyword(p, b"fn"))
}

/// The "=>" of the arrow function at function.
fn arrow_of(f: &PhpcsFile, function: usize) -> Option<usize> {
    for j in function + 1..f.len() {
        if f.is(j, b"=>") && fn_of_arrow(f, j) == Some(function) {
            return Some(j);
        }
        if f.is_any(j, &[b";", b"{"]) {
            return None;
        }
    }
    None
}

fn hint(f: &PhpcsFile, start: usize, end: usize, nullable: bool) -> FormatHint {
    let raw = content(f, start, end);
    let hint = without_whitespace(&raw);
    let nullable = nullable || has_null(&hint);
    FormatHint {
        hint,
        nullable,
        start,
        end,
    }
}

/// FunctionHelper::findReturnTypeHint.
fn return_type_hint(f: &PhpcsFile, function: usize) -> Option<FormatHint> {
    let open = function_paren(f, function)?;
    let mut colon = f.next_effective(f.closer(open)? + 1);
    if f.is_keyword(colon, b"use") {
        let o = colon.and_then(|c| f.next_effective(c + 1));
        let close = o.filter(|&o| f.is(o, b"(")).and_then(|o| f.closer(o))?;
        colon = f.next_effective(close + 1);
    }
    let colon = colon.filter(|&c| f.is(c, b":"))?;
    let start = f.next_effective(colon + 1)?;
    let nullable = f.is(start, b"?");
    let after = if f.is_keyword(function, b"fn") {
        arrow_of(f, function)?
    } else {
        f.next(start + 1, |j| f.is_any(j, &[b"{", b";"]))?
    };
    let end = f.prev_effective(after)?;
    Some(hint(f, start, end, nullable))
}

/// FunctionHelper::getParametersTypeHints without the parameters lacking a type hint.
fn parameter_type_hints(f: &PhpcsFile, n: &Names, function: usize) -> Vec<FormatHint> {
    let Some(open) = function_paren(f, function) else {
        return Vec::new();
    };
    let close = f.closer(open).unwrap_or(open);
    let mut out = Vec::new();
    for i in open + 1..close {
        if !is_variable(f, i) {
            continue;
        }
        let Some(end) = f.prev(i, |p| !(f.is_empty(p) || f.is_any(p, &[b"&", b"..."]))) else {
            continue;
        };
        if !is_type_hint(f, n, end) {
            continue;
        }
        let mut start = type_start(f, n, end);
        let mut nullable = false;
        if let Some(before) = f.prev_effective(start).filter(|&b| f.is(b, b"?")) {
            start = before;
            nullable = true;
        }
        out.push(hint(f, start, end, nullable));
    }
    out
}

/// PropertyHelper::findTypeHint.
fn property_type_hint(f: &PhpcsFile, n: &Names, v: usize) -> Option<FormatHint> {
    let code_end = f.prev(v, |j| {
        f.is_any(j, &[b";", b"}", b"{", b","]) || (f.is(j, b"(") && !n.is_type_operator(j))
    });
    let floor = code_end.unwrap_or(0);
    let mut start = (floor..v).rev().find(|&j| !f.is_empty(j))?;
    for j in (floor..start).rev() {
        if crate::slevomat_phpdoc::is_modifier(f, j) {
            start = j;
        }
    }
    let end = (start..v).rev().find(|&j| is_type_hint(f, n, j))?;
    let mut type_start = type_start(f, n, end);
    let mut nullable = false;
    if let Some(j) = (start..type_start).rev().find(|&j| !f.is_empty(j))
        && f.is(j, b"?")
    {
        type_start = j;
        nullable = true;
    }
    let raw = content(f, type_start, end);
    Some(FormatHint {
        hint: without_whitespace(&raw),
        nullable: nullable || has_null_raw(&raw),
        start: type_start,
        end,
    })
}

/// Calls check for the type hints of the properties and functions the format
/// sniffs register.
pub fn each_type_hint(f: &PhpcsFile, n: &Names, i: usize, mut check: impl FnMut(&FormatHint)) {
    if is_variable(f, i) {
        if is_property(f, i)
            && let Some(t) = property_type_hint(f, n, i)
        {
            check(&t);
        }
        return;
    }
    if let Some(t) = return_type_hint(f, i) {
        check(&t);
    }
    for t in parameter_type_hints(f, n, i) {
        check(&t);
    }
}

/// The sniffs' fixTypeHint.
pub fn fix_type_hint(f: &PhpcsFixer, t: &FormatHint, fixed: &[u8]) {
    f.changeset(|| f.change(t.start, t.end, fixed));
}

/// getTypeHintContentWithoutNull.
fn without_null(f: &PhpcsFile, n: &Names, t: &FormatHint) -> Vec<u8> {
    if is_null(f.content(t.end)) {
        return match (0..t.end).rev().find(|&j| is_only_type_hint(f, n, j)) {
            Some(prev) => content(f, t.start, prev),
            None => Vec::new(),
        };
    }
    let mut out = Vec::new();
    let mut i = t.start;
    while i <= t.end {
        if is_null(f.content(i)) {
            i += 1;
            while i < f.len() && !is_only_type_hint(f, n, i) {
                i += 1;
            }
            if i >= f.len() {
                break;
            }
        }
        out.extend_from_slice(f.content(i));
        i += 1;
    }
    out
}

/// The short nullable and null position part of checkTypeHint.
pub fn nullability(f: &PhpcsFixer, n: &Names, t: &FormatHint, o: &Format, count: usize) {
    if !t.nullable {
        return;
    }
    let short = t.hint.starts_with('?');
    if o.short_nullable == "yes" && count == 2 && !short {
        fix_type_hint(f, t, &[b"?", &without_null(f, n, t)[..]].concat());
    } else if o.short_nullable == "no" && short {
        fix_type_hint(f, t, format!("{}|null", &t.hint[1..]).as_bytes());
    }
    if short || (o.short_nullable == "yes" && count == 2) {
        return;
    }
    if o.null_position == "first" && !is_null(f.content(t.start)) {
        fix_type_hint(f, t, &[b"null|", &without_null(f, n, t)[..]].concat());
    } else if o.null_position == "last" && !is_null(f.content(t.end)) {
        fix_type_hint(f, t, &[&without_null(f, n, t)[..], b"|null"].concat());
    }
}

/// `\s*([|&])\s*` replaced with the operator and the given spaces around it.
pub fn space_operators(v: &[u8], spaced: bool) -> Vec<u8> {
    space_around(v, |c| c == b'|' || c == b'&', spaced)
}

/// `\s*OP\s*` replaced with the operator, with a space on each side when spaced.
pub fn space_around(v: &[u8], is_op: impl Fn(u8) -> bool, spaced: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        let run = v[i..].iter().take_while(|&&c| is_ws(c)).count();
        let op = i + run;
        if op < v.len() && is_op(v[op]) {
            if spaced {
                out.extend_from_slice(&[b' ', v[op], b' ']);
            } else {
                out.push(v[op]);
            }
            i = op + 1;
            i += v[i..].iter().take_while(|&&c| is_ws(c)).count();
            continue;
        }
        let next = if run > 0 { op } else { i + 1 };
        out.extend_from_slice(&v[i..next]);
        i = next;
    }
    out
}

/// `\(\s*` (or `\(\s+` when !all) replaced with "(" and a space when spaced.
pub fn space_after_open(v: &[u8], all: bool, spaced: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        out.push(v[i]);
        if v[i] == b'(' {
            let run = v[i + 1..].iter().take_while(|&&c| is_ws(c)).count();
            if all || run > 0 {
                if spaced {
                    out.push(b' ');
                }
                i += run;
            }
        }
        i += 1;
    }
    out
}

/// `\s*\)` (or `\s+\)` when !all) replaced with ")" and a space before it when spaced.
pub fn space_before_close(v: &[u8], all: bool, spaced: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        let run = v[i..].iter().take_while(|&&c| is_ws(c)).count();
        let close = i + run;
        if close < v.len() && v[close] == b')' && (all || run > 0) {
            if spaced {
                out.push(b' ');
            }
            out.push(b')');
            i = close + 1;
            continue;
        }
        let next = if run > 0 { close } else { i + 1 };
        out.extend_from_slice(&v[i..next]);
        i = next;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaces_operators() {
        assert_eq!(space_operators(b"A |B&  C", false), b"A|B&C");
        assert_eq!(space_operators(b"A|B &C", true), b"A | B & C");
        assert_eq!(space_operators(b"(A )|B", true), b"(A ) | B");
    }

    #[test]
    fn spaces_parentheses() {
        assert_eq!(space_after_open(b"( A&B)|( C)", false, false), b"(A&B)|(C)");
        assert_eq!(space_after_open(b"(A&B)|( C)", true, true), b"( A&B)|( C)");
        assert_eq!(
            space_before_close(b"(A&B )|(C)", false, false),
            b"(A&B)|(C)"
        );
        assert_eq!(
            space_before_close(b"(A&B)|(C  )", true, true),
            b"(A&B )|(C )"
        );
    }

    #[test]
    fn finds_null() {
        assert!(has_null("int|NULL"));
        assert!(!has_null("int|nullable"));
        assert!(has_null_raw(b"int | null"));
        assert!(has_null_raw(b"null |int"));
        assert!(!has_null_raw(b"int | null "));
        assert!(has_null_raw(b"null|int"));
        assert!(!has_null_raw(b"Nullable|int"));
    }
}
