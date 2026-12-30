use crate::class_like::{MemberKind, body_members, body_open};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the default "= null" of properties without a type.
pub struct NoNullPropertyInitialization;

impl Fixer for NoNullPropertyInitialization {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\NoNullPropertyInitializationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/NoNullPropertyInitializationFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        let x = s.index();
        x.has_word(b"null") && x.has_any_word(&[b"class", b"trait"])
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for class in (0..s.len()).rev() {
            if !s.is_any_keyword(Some(class), &[b"class", b"trait"]) {
                continue;
            }
            let Some(open) = body_open(s, class) else {
                continue;
            };
            for member in body_members(s, open) {
                let is_untyped = s
                    .prev_meaningful(member.index)
                    .is_some_and(|p| s.is_property_modifier(p) || s.is_keyword(Some(p), b"final"));
                if member.kind == MemberKind::Property && is_untyped {
                    changed |= clear_defaults(s, member.index);
                }
            }
        }
        s.clear_empty_tokens();
        changed
    }
}

/// Clears the defaults in "$a = null, $b = null", up to one that is not null.
fn clear_defaults(s: &mut Stream, first: usize) -> bool {
    let mut changed = false;
    let mut next = Some(first);
    while let Some(variable) = next.filter(|&i| s.kind(i) == Kind::Variable) {
        let mut end = variable;
        if let Some(null) = null_default(s, variable) {
            for i in variable + 1..=null {
                let t = s.at(i);
                if !t.is_comment() && !(t.kind == Kind::Whitespace && t.has_newline()) {
                    s.clear(i);
                }
            }
            changed = true;
            end = null;
        } else if let Some(equals) = s
            .next_meaningful(variable)
            .filter(|&i| s.is_punct(Some(i), b"="))
        {
            end = s.next_meaningful(equals).unwrap_or(equals);
        }
        next = s
            .next_meaningful(end)
            .filter(|&comma| s.is_punct(Some(comma), b","))
            .and_then(|comma| s.next_meaningful(comma));
    }
    changed
}

fn null_default(s: &Stream, variable: usize) -> Option<usize> {
    let equals = s.next_meaningful(variable);
    if !s.is_punct(equals, b"=") {
        return None;
    }
    let mut value = s.next_meaningful(equals?);
    if s.is_punct(value, b"\\") {
        value = s.next_meaningful(value?);
    }
    value.filter(|&i| {
        matches!(s.kind(i), Kind::Ident | Kind::Keyword)
            && s.at(i).value.eq_ignore_ascii_case(b"null")
    })
}
