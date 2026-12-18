use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::is_exact_name;
use crate::stream::Stream;
use crate::token::Kind;

/// Lowercases true, false and null, except in types.
pub struct LowerCaseConstantSniff;

impl Fixer for LowerCaseConstantSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseConstantSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/PHP/LowerCaseConstantSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        recase_constants(s, <[u8]>::to_ascii_lowercase)
    }
}

/// Applies recase to each true, false and null that is not part of a type.
pub(super) fn recase_constants(s: &mut Stream, recase: fn(&[u8]) -> Vec<u8>) -> bool {
    let mut found = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if s.kind(i) != Kind::Keyword {
            found.push(i);
            i += 1;
            continue;
        }
        let after_use = s.is_keyword(s.prev_non_whitespace(i), b"use");
        i = match s.at(i).value.to_ascii_lowercase().as_slice() {
            b"const" if !after_use => s.next_punct(i, &[b"="]).unwrap_or(i + 1),
            b"public" | b"private" | b"protected" | b"public(set)" | b"private(set)"
            | b"protected(set)" | b"var" | b"static" | b"readonly" | b"final" | b"abstract" => {
                (i + 1..s.len())
                    .find(|&j| !s.at(j).is_trivia() && !is_property_type_part(s, j))
                    .unwrap_or(s.len())
            }
            b"function" | b"fn" if !after_use => declaration_end(s, i, &mut found).unwrap_or(i + 1),
            _ => i + 1,
        };
    }
    let mut changed = false;
    for i in found {
        if is_constant(s, i) {
            let want = recase(&s.at(i).value);
            if want != s.at(i).value {
                s.set_value(i, want);
                changed = true;
            }
        }
    }
    changed
}

fn is_property_type_part(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    match t.kind {
        Kind::Ident => true,
        Kind::Keyword => matches!(
            t.value.to_ascii_lowercase().as_slice(),
            b"callable" | b"array" | b"namespace"
        ),
        Kind::Punct => matches!(t.value.as_slice(), b"\\" | b"|" | b"&" | b"(" | b")" | b"?"),
        _ => false,
    }
}

/// Where the declaration of the function at keyword ends: at its body, "=>" or
/// ";". Adds the tokens of its default values to found.
fn declaration_end(s: &Stream, keyword: usize, found: &mut Vec<usize>) -> Option<usize> {
    let open = (keyword + 1..s.len()).find(|&j| {
        let t = s.at(j);
        !t.is_trivia() && t.value != b"&" && !matches!(t.kind, Kind::Ident | Kind::Keyword)
    })?;
    if !s.is_punct(Some(open), b"(") {
        return None;
    }
    let close = s.match_forward(open)?;
    let mut depth = 0;
    let mut in_default = false;
    for j in open + 1..close {
        if s.kind(j) == Kind::Punct {
            match s.at(j).value.as_slice() {
                b"(" | b"[" | b"{" => depth += 1,
                b")" | b"]" | b"}" => depth -= 1,
                b"=" if depth == 0 => in_default = true,
                b"," if depth == 0 => in_default = false,
                _ => {}
            }
        }
        if in_default {
            found.push(j);
        }
    }
    let ends: &[&[u8]] = if s.is_keyword(Some(keyword), b"fn") {
        &[b"=>"]
    } else {
        &[b"{", b";"]
    };
    Some(s.next_punct(close, ends).unwrap_or(close))
}

/// The token at i is the constant true, false or null, not a name spelled like it.
fn is_constant(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    if t.kind != Kind::Ident
        || !matches!(
            t.value.to_ascii_lowercase().as_slice(),
            b"true" | b"false" | b"null"
        )
        || is_exact_name(s, i)
    {
        return false;
    }
    let next = s.next_non_whitespace(i);
    if s.is_any_punct(next, &[b"::", b"("]) || s.is_punct(Some(i + 1), b"\\") {
        return false;
    }
    // "\null" is the constant, "Writer\Null" a class
    if i > 1
        && s.is_punct(Some(i - 1), b"\\")
        && matches!(s.kind(i - 2), Kind::Ident | Kind::Keyword)
    {
        return false;
    }
    let before_colon = s.is_punct(next, b":");
    let Some(prev) = s.prev_non_whitespace(i) else {
        return !before_colon;
    };
    // the label of a goto
    if before_colon && s.is_any_punct(Some(prev), &[b";", b"{", b"}"]) {
        return false;
    }
    !matches!(
        s.at(prev).value.to_ascii_lowercase().as_slice(),
        b"->"
            | b"?->"
            | b"::"
            | b"function"
            | b"const"
            | b"class"
            | b"interface"
            | b"trait"
            | b"enum"
            | b"extends"
            | b"implements"
            | b"new"
            | b"namespace"
            | b"use"
            | b"insteadof"
            | b"goto"
    )
}
