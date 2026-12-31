use crate::calls::{ident, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::fix_test_bodies;
use crate::stream::Stream;
use crate::token::Kind;

/// Uses an assertion per type: "assertInternalType('array', $a)" ->
/// "assertIsArray($a)".
pub struct PhpUnitDedicateAssertInternalType;

impl Fixer for PhpUnitDedicateAssertInternalType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertInternalTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitDedicateAssertInternalTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        -16
    }

    fn is_risky(&self) -> bool {
        true
    }

    /// PHP-CS-Fixer has the target option, but does not use it.
    fn with_config(&self, options: &crate::json::Value) -> Option<Box<dyn Fixer>> {
        options.get("target");
        Some(Box::new(Self))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_test_bodies(s, |s, open, close| {
            let mut changed = false;
            for i in own_calls(s, open, close).into_iter().rev() {
                if let Some((name, argument)) = dedicated(s, i) {
                    s.replace_range(i, argument - 1, vec![ident(&name), punct(b"(")]);
                    changed = true;
                }
            }
            changed
        })
    }
}

/// The calls in the class, without those in anonymous classes.
fn own_calls(s: &Stream, open: usize, close: usize) -> Vec<usize> {
    let mut calls = Vec::new();
    let mut i = open;
    while i < close {
        if s.is_anonymous_class(i) {
            let body = s.next_punct(i, &[b"{"]);
            i = body.and_then(|body| s.match_forward(body)).unwrap_or(i);
        } else if s.kind(i) == Kind::Ident && is_negated(&s.at(i).value).is_some() {
            calls.push(i);
        }
        i += 1;
    }
    calls
}

fn is_negated(name: &[u8]) -> Option<bool> {
    if name.eq_ignore_ascii_case(b"assertInternalType") {
        return Some(false);
    }
    name.eq_ignore_ascii_case(b"assertNotInternalType")
        .then_some(true)
}

/// The new assertion and the start of the argument after the type.
fn dedicated(s: &Stream, i: usize) -> Option<(Vec<u8>, usize)> {
    let open = s
        .next_meaningful(i)
        .filter(|&open| s.is_punct(Some(open), b"("))?;
    let name = s
        .next_meaningful(open)
        .filter(|&name| s.at(name).is_literal())?;
    let comma = s
        .next_meaningful(name)
        .filter(|&comma| s.is_punct(Some(comma), b","))?;
    let v = &s.at(name).value;
    let is_quote = |c: &u8| matches!(c, b'\'' | b'"');
    let start = v.iter().position(|c| !is_quote(c))?;
    let end = v.iter().rposition(|c| !is_quote(c))?;
    let assertion: &[u8] = match &v[start..=end] {
        b"array" => b"Array",
        b"boolean" | b"bool" => b"Bool",
        b"double" | b"float" | b"real" => b"Float",
        b"integer" | b"int" => b"Int",
        b"null" => b"Null",
        b"numeric" => b"Numeric",
        b"object" => b"Object",
        b"resource" => b"Resource",
        b"string" => b"String",
        b"scalar" => b"Scalar",
        b"callable" => b"Callable",
        b"iterable" => b"Iterable",
        _ => return None,
    };
    let verb: &[u8] = match (assertion, is_negated(&s.at(i).value)?) {
        (b"Null", false) => b"assert",
        (b"Null", true) => b"assertNot",
        (_, false) => b"assertIs",
        (_, true) => b"assertIsNot",
    };
    Some(([verb, assertion].concat(), s.next_meaningful(comma)?))
}
