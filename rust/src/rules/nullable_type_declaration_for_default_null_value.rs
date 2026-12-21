use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Makes the type of a parameter that defaults to null nullable: "int $a = null" -> "?int $a = null".
pub struct NullableTypeDeclarationForDefaultNullValue;

impl Fixer for NullableTypeDeclarationForDefaultNullValue {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\NullableTypeDeclarationForDefaultNullValueFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/NullableTypeDeclarationForDefaultNullValueFixer.php")
    }

    fn priority(&self) -> i32 {
        3
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"null")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.kind(i) != Kind::Variable
                || !defaults_to_null(s, i)
                || s.enclosing_parameter_list(i).is_none()
            {
                continue;
            }
            let mut end = s.prev_non_whitespace(i);
            if let Some(reference) = end.filter(|_| s.is_punct(end, b"&")) {
                end = s.prev_non_whitespace(reference);
            }
            let Some((start, end)) = end.and_then(|end| Some((type_start(s, end)?, end))) else {
                continue;
            };
            changed |= make_nullable(s, start, end);
        }
        changed
    }
}

/// Adds null to the type in start..=end, unless it is part of it.
pub(super) fn make_nullable(s: &mut Stream, start: usize, end: usize) -> bool {
    let name: Vec<&[u8]> = s.tokens()[start..=end]
        .iter()
        .filter(|t| !t.is_trivia())
        .map(|t| t.value.as_slice())
        .collect();
    let name = name.concat().to_ascii_lowercase();
    let accepts_null = name.starts_with(b"?")
        || name == b"mixed"
        || name.split(|&c| c == b'|').any(|member| member == b"null");
    if accepts_null {
        return false;
    }
    let is_union = name.contains(&b'|');
    let is_intersection = !is_union && name.contains(&b'&');
    let punct = |v: &[u8]| Token::new(Kind::Punct, v);
    if is_union || is_intersection {
        let mut null = vec![punct(b"|"), Token::new(Kind::Ident, b"null")];
        if is_intersection {
            null.insert(0, punct(b")"));
        }
        s.insert_slice_at(end + 1, null);
    }
    if !is_union {
        s.insert_at(start, punct(if is_intersection { b"(" } else { b"?" }));
    }
    true
}

fn defaults_to_null(s: &Stream, variable: usize) -> bool {
    let equals = s.next_non_whitespace(variable);
    let null = equals
        .filter(|_| s.is_punct(equals, b"="))
        .and_then(|equals| s.next_non_whitespace(equals));
    null.is_some_and(|null| {
        s.kind(null) == Kind::Ident
            && s.at(null).value.eq_ignore_ascii_case(b"null")
            && s.is_any_punct(s.next_non_whitespace(null), &[b",", b")"])
    })
}

/// The first token of the type that ends at end.
pub(super) fn type_start(s: &Stream, end: usize) -> Option<usize> {
    let mut start = if s.is_punct(Some(end), b")") {
        group_open(s, end)?
    } else {
        Some(end).filter(|&end| s.is_type_name(end))?
    };
    while let Some(prev) = s.prev_non_whitespace(start) {
        if s.is_type_part(prev) {
            start = prev;
        } else if let Some(open) = group_open(s, prev) {
            start = open;
        } else {
            break;
        }
    }
    Some(start)
}

/// The "(" of the "(A&B)" that ends at close.
fn group_open(s: &Stream, close: usize) -> Option<usize> {
    let open = s
        .match_backward(close)
        .filter(|_| s.is_punct(Some(close), b")"))?;
    let mut inner = open + 1..close;
    let is_type = inner.clone().all(|k| {
        s.kind(k) == Kind::Whitespace
            || s.is_type_name(k)
            || s.is_any_punct(Some(k), &[b"&", b"\\"])
    });
    (is_type && inner.any(|k| s.is_punct(Some(k), b"&"))).then_some(open)
}
