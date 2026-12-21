use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

use super::static_lambda::lambda_body;

/// Uses "self" in a class instead of its name.
pub struct SelfAccessor;

impl Fixer for SelfAccessor {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\SelfAccessorFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/SelfAccessorFixer.php")
    }

    fn priority(&self) -> i32 {
        -11
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_any_keyword(Some(i), &[b"class", b"interface"])
                && !s.is_anonymous_class(i)
                && let Some(name) = s
                    .next_non_whitespace(i)
                    .filter(|&name| s.kind(name) == Kind::Ident)
                && let Some(open) = body_open(s, name)
                && let Some(close) = s.match_forward(open)
            {
                let class = Class {
                    name: s.at(name).value.to_vec(),
                    namespace: namespace(s, i),
                };
                let (close, replaced) = class.replace(s, open, close);
                changed |= replaced;
                // a class in one of the methods is not looked at on its own
                i = close;
            }
            i += 1;
        }
        changed
    }
}

fn body_open(s: &Stream, i: usize) -> Option<usize> {
    s.next_punct(i, &[b"{", b";"])
        .filter(|&open| s.is_punct(Some(open), b"{"))
}

/// The parts of the namespace that the class at i is in.
fn namespace(s: &Stream, i: usize) -> Vec<Vec<u8>> {
    for start in (0..i).rev() {
        if !s.is_keyword(Some(start), b"namespace") {
            continue;
        }
        let mut parts = Vec::new();
        let mut next = s.next_meaningful(start);
        while let Some(part) = next.filter(|&part| s.kind(part) == Kind::Ident) {
            parts.push(s.at(part).value.to_vec());
            next = s.next_meaningful(part);
            if !s.is_punct(next, b"\\") {
                break;
            }
            next = next.and_then(|slash| s.next_meaningful(slash));
        }
        // "namespace\Foo" declares nothing
        if s.is_any_punct(next, &[b";", b"{"]) {
            return parts;
        }
    }
    Vec::new()
}

struct Class {
    name: Vec<u8>,
    namespace: Vec<Vec<u8>>,
}

impl Class {
    /// Returns where the body ends after that, and if there was a reference.
    fn replace(&self, s: &mut Stream, open: usize, mut close: usize) -> (usize, bool) {
        let mut changed = false;
        let mut signature_end = None;
        let mut i = open + 1;
        while i < close {
            if signature_end == Some(i) {
                signature_end = None;
            }
            if let Some(end) = skipped_end(s, i) {
                i = end;
            } else if s.is_keyword(Some(i), b"function") {
                let parameters = s.next_punct(i, &[b"("]).filter(|&open| open < close);
                if let Some(parameters) = parameters {
                    signature_end = s.next_punct(parameters, &[b"{", b";"]);
                    i = parameters;
                }
            } else if s.kind(i) == Kind::Ident
                && s.at(i).value.eq_ignore_ascii_case(&self.name)
                && let Some(start) = self.reference_start(s, i, signature_end.is_some())
            {
                s.set_value(i, b"self");
                if start < i {
                    s.replace_range(start, i - 1, Vec::new());
                    close -= i - start;
                    signature_end = signature_end.map(|end| end - (i - start));
                    i = start;
                }
                changed = true;
            }
            i += 1;
        }
        (close, changed)
    }

    /// The first token of the name that ends at i, if it stands for the class.
    fn reference_start(&self, s: &Stream, i: usize, in_signature: bool) -> Option<usize> {
        let next = s.next_meaningful(i);
        if s.is_punct(next, b"\\") {
            return None;
        }
        let mut start = i;
        let mut before = s.prev_meaningful(i);
        if s.is_punct(before, b"\\") {
            start = self.qualified_start(s, i)?;
            before = s.prev_meaningful(start);
        }
        let prev = before?;
        if s.kind(prev) == Kind::Ident || s.is_any_punct(before, &[b"->", b"?->", b"::"]) {
            return None;
        }
        let is_reference = s.is_any_keyword(before, &[b"new", b"instanceof"])
            || s.is_punct(next, b"::")
            || (in_signature && starts_type(s, prev));
        is_reference.then_some(start)
    }

    /// The first "\" of "\Full\Name", when it is in the namespace of the class.
    fn qualified_start(&self, s: &Stream, name: usize) -> Option<usize> {
        let slash_before = |i: usize| {
            s.prev_meaningful(i)
                .filter(|&slash| s.is_punct(Some(slash), b"\\"))
        };
        let mut slash = slash_before(name)?;
        for part in self.namespace.iter().rev() {
            let i = s.prev_meaningful(slash).filter(|&i| {
                s.kind(i) == Kind::Ident && s.at(i).value.eq_ignore_ascii_case(part)
            })?;
            slash = slash_before(i)?;
        }
        Some(slash)
    }
}

/// The end of the function without a name or anonymous class at i, where "self"
/// can be another class.
fn skipped_end(s: &Stream, i: usize) -> Option<usize> {
    if s.is_anonymous_class(i) {
        return s.match_forward(body_open(s, i)?);
    }
    if !s.is_any_keyword(Some(i), &[b"fn", b"function"]) {
        return None;
    }
    let (_, end) = lambda_body(s, i)?;
    // PHP-CS-Fixer also skips what follows an arrow function
    if s.is_keyword(Some(i), b"fn") {
        return s.next_meaningful(end);
    }
    Some(end)
}

/// A type in a signature follows the token at i.
fn starts_type(s: &Stream, i: usize) -> bool {
    if s.is_punct(Some(i), b"(") {
        // not the "A" of "(A&B)|C"
        let before = s.prev_meaningful(i);
        return !s.is_any_punct(before, &[b"(", b",", b"|", b"?", b":"])
            && !s.is_any_keyword(before, &[b"public", b"protected", b"private", b"readonly"])
            && !before.is_some_and(|p| s.kind(p) == Kind::AttributeEnd);
    }
    s.is_any_punct(Some(i), &[b",", b"?", b"|"])
        || (s.is_punct(Some(i), b":") && s.is_return_type_colon(i))
}
