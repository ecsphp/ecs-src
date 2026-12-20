use crate::class_like::{MemberKind, body_members, body_open};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::signatures::parentheses;
use crate::stream::Stream;
use crate::token::Kind;

/// Lowercases casts and native types: "(INT) $a", "function (Int $a): VOID" ->
/// "(int) $a", "function (int $a): void".
pub struct LowerCaseTypeSniff;

const MODIFIERS: &[&[u8]] = &[
    b"public",
    b"protected",
    b"private",
    b"readonly",
    b"final",
    b"public(set)",
    b"protected(set)",
    b"private(set)",
];

impl Fixer for LowerCaseTypeSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseTypeSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/PHP/LowerCaseTypeSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        // the edits only change letters, so no index moves
        let mut types = Vec::new();
        for i in 0..s.len() {
            if let Some(cast) = s.phpcs_cast_type_at(i) {
                types.push(cast);
            } else if s.is_any_keyword(Some(i), &[b"function", b"fn"]) {
                signature_types(s, i, &mut types);
            } else if s.is_class_like(i) && !s.is_member_name(i) {
                member_types(s, i, &mut types);
            }
        }
        let mut changed = false;
        for i in types {
            let lower = s.at(i).value.to_ascii_lowercase();
            if lower != s.at(i).value {
                s.set_value(i, lower);
                changed = true;
            }
        }
        changed
    }
}

/// Adds each part of the type between two tokens that is one native type.
fn native_types(s: &Stream, start: usize, end: usize, types: &mut Vec<usize>) {
    let tokens = (start..end).filter(|&i| !s.at(i).is_trivia());
    let mut part = Vec::new();
    let mut flush = |part: &mut Vec<usize>| {
        if let [i] = part[..]
            && s.at(i).names_native_type()
        {
            types.push(i);
        }
        part.clear();
    };
    for i in tokens {
        if s.is_any_punct(Some(i), &[b"|", b"&", b"(", b")", b"?"]) {
            flush(&mut part);
        } else {
            part.push(i);
        }
    }
    flush(&mut part);
}

fn signature_types(s: &Stream, function: usize, types: &mut Vec<usize>) {
    let Some((open, close)) = parentheses(s, function) else {
        return;
    };
    let mut start = open + 1;
    let mut i = open + 1;
    while i <= close {
        if let Some(end) = s.attribute_end(i) {
            i = end;
            start = end + 1;
        } else if i == close || s.is_punct(Some(i), b",") {
            parameter_type(s, start, i, types);
            start = i + 1;
        } else if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
            i = s.match_forward(i).unwrap_or(i);
        }
        i += 1;
    }
    let mut colon = s.next_meaningful(close);
    if s.is_keyword(colon, b"use") {
        let import = colon.and_then(|keyword| s.next_meaningful(keyword));
        colon = import
            .and_then(|import| s.match_forward(import))
            .and_then(|end| s.next_meaningful(end));
    }
    if let Some(colon) = colon.filter(|_| s.is_punct(colon, b":")) {
        let end = s.next_punct(colon, &[b"{", b";", b"=>"]);
        native_types(s, colon + 1, end.unwrap_or(s.len()), types);
    }
}

fn parameter_type(s: &Stream, mut start: usize, end: usize, types: &mut Vec<usize>) {
    let Some(variable) = (start..end).find(|&i| s.kind(i) == Kind::Variable) else {
        return;
    };
    while start < variable && (s.at(start).is_trivia() || s.is_any_keyword(Some(start), MODIFIERS))
    {
        start += 1;
    }
    let mut end = variable;
    for mark in [&b"..."[..], b"&"] {
        if let Some(i) = s
            .prev_meaningful(end)
            .filter(|&i| s.is_punct(Some(i), mark))
        {
            end = i;
        }
    }
    if start < end {
        native_types(s, start, end, types);
    }
}

fn member_types(s: &Stream, class: usize, types: &mut Vec<usize>) {
    let Some(open) = body_open(s, class) else {
        return;
    };
    for member in body_members(s, open) {
        match member.kind {
            MemberKind::Const => constant_type(s, member.index, types),
            MemberKind::Property => property_type(s, member.index, types),
            _ => {}
        }
    }
}

fn constant_type(s: &Stream, keyword: usize, types: &mut Vec<usize>) {
    let equals = s
        .next_punct(keyword, &[b"=", b";"])
        .filter(|&i| s.is_punct(Some(i), b"="));
    if let Some(name) = equals.and_then(|equals| s.prev_meaningful(equals))
        && name > keyword
    {
        native_types(s, keyword + 1, name, types);
    }
}

/// Goes back over the type of the property, up to the modifiers.
fn property_type(s: &Stream, variable: usize, types: &mut Vec<usize>) {
    let mut start = variable;
    while let Some(i) = s.prev_meaningful(start) {
        let is_part = match s.kind(i) {
            Kind::Ident => true,
            Kind::Keyword => {
                !s.is_any_keyword(Some(i), MODIFIERS)
                    && !s.is_any_keyword(Some(i), &[b"static", b"var"])
            }
            _ => s.is_any_punct(Some(i), &[b"|", b"&", b"(", b")", b"?", b"\\"]),
        };
        if !is_part {
            break;
        }
        start = i;
    }
    native_types(s, start, variable, types);
}
