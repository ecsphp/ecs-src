//! The parameters of a function as PHP_CodeSniffer finds them.

use crate::phpcs_file::PhpcsFile;
use crate::token::Kind;

#[derive(Default)]
pub struct Parameter {
    /// The variable.
    pub name: usize,
    pub has_type: bool,
    pub is_variadic: bool,
    /// The parameter is a property too.
    pub is_promoted: bool,
    /// The first token of the default value.
    pub default: Option<usize>,
    /// The "," or ")" behind.
    pub end: usize,
}

/// File::getMethodParameters, for the parameters in the "(" at open.
pub fn parameters(f: &PhpcsFile, open: usize) -> Vec<Parameter> {
    let Some(close) = f.closer(open) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut current = Parameter::default();
    let mut name = None;
    let mut i = open;
    while i < close {
        i += 1;
        let has_default = current.default.is_some();
        if f.is_any(i, &[b"(", b")"]) && i != close && f.partner(i).is_some() {
            if !has_default && groups_types(f, i, open) {
                current.has_type = true;
            } else {
                i = f.closer(i).unwrap_or(i);
            }
            continue;
        }
        if f.is_any(i, &[b"[", b"{"]) || f.kind(i) == Kind::AttributeStart {
            i = f.closer(i).unwrap_or(i);
            continue;
        }
        if f.is_argument_name(i) {
            continue;
        }
        match f.kind(i) {
            Kind::Variable => name = Some(i),
            Kind::Ident => current.has_type |= !has_default,
            Kind::Keyword => {
                let is_array = f.is_keyword(i, b"array") && !f.is(f.next_effective(i + 1), b"(");
                if f.is_keyword(i, b"callable") {
                    current.has_type = true;
                } else if is_array || f.is_any_keyword(i, &[b"static", b"namespace"]) {
                    current.has_type |= !has_default;
                } else if is_modifier(f, i) {
                    current.is_promoted |= !has_default;
                }
            }
            Kind::Punct if f.is(i, b"&") => {
                let next = f.next_effective(i + 1);
                let is_reference = next.is_some_and(|n| f.kind(n) == Kind::Variable);
                if !is_reference && !f.is(next, b"...") {
                    current.has_type |= !has_default;
                }
            }
            Kind::Punct if f.is(i, b"...") => current.is_variadic = true,
            Kind::Punct if f.is(i, b"=") => current.default = f.next_effective(i + 1),
            Kind::Punct if i == close || f.is(i, b",") => {
                if let Some(name) = name.take() {
                    current.name = name;
                    current.end = i;
                    found.push(std::mem::take(&mut current));
                }
            }
            _ => {}
        }
    }
    found
}

fn is_modifier(f: &PhpcsFile, i: usize) -> bool {
    let word = f.orig(i).to_ascii_lowercase();
    matches!(
        word.as_slice(),
        b"public" | b"protected" | b"private" | b"readonly"
    ) || word.ends_with(b"(set)")
}

/// The "(" or ")" at i is part of a type like "(A&B)|null".
fn groups_types(f: &PhpcsFile, i: usize, open: usize) -> bool {
    let start = f.partner(i).map_or(i, |partner| partner.min(i));
    f.prev_effective(start).is_some_and(|p| {
        p == open
            || f.is_any(p, &[b",", b"|"])
            || f.kind(p) == Kind::AttributeEnd
            || f.kind(p) == Kind::Keyword && (is_modifier(f, p) || f.is_keyword(p, b"final"))
    })
}
