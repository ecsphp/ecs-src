use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Drops the null of "return null;" where the return type does not need it.
pub struct SimplifiedNullReturn;

impl Fixer for SimplifiedNullReturn {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ReturnNotation\SimplifiedNullReturnFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ReturnNotation/SimplifiedNullReturnFixer.php")
    }

    fn priority(&self) -> i32 {
        16
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"return") || s.is_member_name(i) {
                continue;
            }
            let Some(null) = s
                .next_non_whitespace(i)
                .filter(|&n| s.at(n).value.eq_ignore_ascii_case(b"null"))
            else {
                continue;
            };
            let Some(end) = s
                .next_non_whitespace(null)
                .filter(|&n| s.is_punct(Some(n), b";") && !needs_value(s, i))
            else {
                continue;
            };
            for j in (i + 1..end).rev() {
                s.remove_at(j);
            }
            changed = true;
        }
        changed
    }
}

/// The function around i declares a type that has null, or i is in a property hook.
fn needs_value(s: &Stream, i: usize) -> bool {
    let mut depth = 0;
    for j in (0..i).rev() {
        if s.is_punct(Some(j), b"}") {
            depth += 1;
        } else if s.is_punct(Some(j), b"{") {
            if depth > 0 {
                depth -= 1;
            } else if s.prev_meaningful(j).is_some_and(|p| {
                s.kind(p) == Kind::Ident && s.at(p).value.eq_ignore_ascii_case(b"get")
            }) {
                return true;
            } else if let Some(owner) = s.brace_owner(j) {
                if s.is_keyword(Some(owner), b"function") {
                    return returns_null(s, owner, j);
                }
                if s.is_class_like(owner) {
                    return false;
                }
            }
        }
    }
    false
}

fn returns_null(s: &Stream, function: usize, body: usize) -> bool {
    // the type follows the last ")" that is not part of it
    let colon = (function..body)
        .rev()
        .find(|&j| s.is_punct(Some(j), b":") && s.is_punct(s.prev_meaningful(j), b")"));
    let Some(colon) = colon else {
        return false;
    };
    let ty: Vec<u8> = (colon + 1..body)
        .filter(|&j| !s.at(j).is_trivia())
        .flat_map(|j| s.at(j).value.to_ascii_lowercase())
        .collect();
    ty.starts_with(b"?")
        || ty
            .split(|c| matches!(c, b'|' | b'&' | b'(' | b')'))
            .any(|part| matches!(part, b"null" | b"mixed" | b"\\null" | b"\\mixed"))
}
