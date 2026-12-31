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
            let Some(end) = null_end(s, i).filter(|_| !needs_value(s, i)) else {
                continue;
            };
            for j in i + 1..end {
                if is_removed(s, j) {
                    s.clear(j);
                }
            }
            changed = true;
        }
        s.clear_empty_tokens();
        changed
    }
}

/// The ";" or "?>" of a return of "null", also in parentheses.
fn null_end(s: &Stream, keyword: usize) -> Option<usize> {
    let mut value = Vec::new();
    let mut i = s.next_meaningful(keyword)?;
    while !s.is_punct(Some(i), b";") && s.kind(i) != Kind::CloseTag {
        value.extend_from_slice(&s.at(i).value);
        i = s.next_meaningful(i)?;
    }
    let value = value.to_ascii_lowercase();
    let start = value.iter().take_while(|&&c| c == b'(').count();
    let end = value.iter().rposition(|&c| c != b')')? + 1;
    (value.get(start..end) == Some(b"null")).then_some(i)
}

/// Comments stay, and the space around them and before "?>".
fn is_removed(s: &Stream, i: usize) -> bool {
    if s.at(i).is_comment() {
        return false;
    }
    let is_kept_space = s.at(i + 1).is_comment()
        || s.kind(i + 1) == Kind::CloseTag
        || (s.at(i - 1).is_comment() && s.is_punct(Some(i + 1), b";"));
    s.kind(i) != Kind::Whitespace || !is_kept_space
}

/// The function around i declares a type, or i is in a property hook.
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
                    return has_return_type(s, owner, j);
                }
                if s.is_class_like(owner) {
                    return false;
                }
            }
        }
    }
    false
}

/// Any type but "void".
fn has_return_type(s: &Stream, function: usize, body: usize) -> bool {
    // the type follows the last ")" that is not part of it
    (function..body)
        .rev()
        .find(|&j| s.is_punct(Some(j), b":") && s.is_punct(s.prev_meaningful(j), b")"))
        .and_then(|colon| s.next_meaningful(colon))
        .is_some_and(|ty| !s.at(ty).value.eq_ignore_ascii_case(b"void"))
}
