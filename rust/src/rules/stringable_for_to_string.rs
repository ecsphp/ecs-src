use crate::calls::{ident, punct, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds "implements \Stringable" to classes with a __toString() method.
pub struct StringableForToString;

impl Fixer for StringableForToString {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\StringableForToStringFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/StringableForToStringFixer.php")
    }

    fn priority(&self) -> i32 {
        37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut names = vec![b"stringable".to_vec()];
        let mut i = 0;
        while i < s.len() {
            if s.is_keyword(Some(i), b"namespace") {
                names.clear();
            } else if s.is_keyword(Some(i), b"use") {
                names.extend(stringable_import(s, i));
            } else if s.is_keyword(Some(i), b"class")
                && let Some(open) = s.next_punct(i, &[b"{"])
                && has_to_string(s, open)
                && !implements_any(s, i, open, &names)
            {
                add_interface(s, i);
                changed = true;
            }
            i += 1;
        }
        changed
    }
}

/// The name that the import at i gives to the global interface, in lower case.
fn stringable_import(s: &Stream, i: usize) -> Option<Vec<u8>> {
    let mut next = s.next_meaningful(i);
    if s.is_any_keyword(next, &[b"function", b"const"]) {
        next = s.next_meaningful(next?);
    }
    let mut full = Vec::new();
    let mut short = Vec::new();
    while let Some(i) = next {
        let t = s.at(i);
        if s.is_keyword(next, b"as") {
            short = s.at(s.next_meaningful(i)?).value.to_vec();
            break;
        }
        if t.kind == Kind::Ident {
            short = t.value.to_vec();
        } else if !t.is(Kind::Punct, b"\\") {
            break;
        }
        full.extend_from_slice(&t.value);
        next = s.next_meaningful(i);
    }
    let name = full.strip_prefix(b"\\").unwrap_or(&full);
    name.eq_ignore_ascii_case(b"stringable")
        .then(|| short.to_ascii_lowercase())
}

fn has_to_string(s: &Stream, open: usize) -> bool {
    let Some(close) = s.match_forward(open) else {
        return false;
    };
    let mut i = open + 1;
    while i < close {
        if s.is_punct(Some(i), b"{") {
            i = s.match_forward(i).unwrap_or(i);
        } else if s.is_keyword(Some(i), b"function")
            && s.next_meaningful(i)
                .is_some_and(|name| s.at(name).value.eq_ignore_ascii_case(b"__toString"))
        {
            return true;
        }
        i += 1;
    }
    false
}

fn implements_any(s: &Stream, class: usize, open: usize, names: &[Vec<u8>]) -> bool {
    let Some(start) = (class..open).find(|&i| s.is_keyword(Some(i), b"implements")) else {
        return false;
    };
    s.tokens()[start + 1..open]
        .split(|t| t.is(Kind::Punct, b","))
        .map(|interface| {
            let name = interface.iter().filter(|t| !t.is_trivia());
            name.flat_map(|t| t.value.to_ascii_lowercase())
                .collect::<Vec<u8>>()
        })
        .any(|name| name == b"\\stringable" || names.contains(&name))
}

fn add_interface(s: &mut Stream, class: usize) {
    let mut tokens = vec![punct(b"\\"), ident(b"Stringable")];
    let place = (class + 1..s.len())
        .find(|&i| s.is_keyword(Some(i), b"implements") || s.is_punct(Some(i), b"{"));
    let Some(place) = place else {
        return;
    };
    if s.is_punct(Some(place), b"{") {
        let before = s.prev_meaningful(place).unwrap_or(class);
        tokens.splice(
            ..0,
            [space(), Token::new(Kind::Keyword, b"implements"), space()],
        );
        s.insert_slice_at(before + 1, tokens);
    } else if let Some(first) = s.next_meaningful(place) {
        tokens.extend([punct(b","), space()]);
        s.insert_slice_at(first, tokens);
    }
}
