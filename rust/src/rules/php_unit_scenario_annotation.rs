use std::ops::Range;
use std::sync::LazyLock;

use regex::bytes::Regex;

use crate::calls::block_end;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::imports::resolve;
use crate::phpunit::{doc_comment_place, fix_test_bodies};
use crate::stream::Stream;
use crate::token::Kind;

/// Replaces the PHPUnit annotation "@scenario" with "@test".
#[derive(Default)]
pub struct PhpUnitScenarioAnnotation {}

impl Fixer for PhpUnitScenarioAnnotation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitScenarioAnnotationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitScenarioAnnotationFixer.php")
    }

    fn priority(&self) -> i32 {
        11
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_test_bodies(s, |s, open, close| {
            let mut changed = false;
            let mut i = open + 1;
            while i < close {
                if let Some(end) = block_end(s, i) {
                    i = end;
                } else if s.is_keyword(Some(i), b"function") {
                    changed |= rename_tag(s, i).is_some();
                }
                i += 1;
            }
            changed
        })
    }
}

fn rename_tag(s: &mut Stream, function: usize) -> Option<()> {
    static SCENARIO: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?m)^[\t ]*(?:/\*\*|\*)?[\t ]*(@scenario:?)(?:\s|\*/)").expect("valid")
    });
    let mut name = s.next_meaningful(function)?;
    if s.is_punct(Some(name), b"&") {
        name = s.next_meaningful(name)?;
    }
    let doc = doc_comment_place(s, function).filter(|&i| s.kind(i) == Kind::DocComment)?;
    if s.is_punct(Some(name), b"(") || s.at(name).value.starts_with(b"test") {
        return None;
    }
    let v = s.at(doc).value.to_vec();
    let Range { start, end } = SCENARIO.captures(&v)?.get(1)?.range();
    if has_test_tag(&v) || has_test_attribute(s, function) {
        return None;
    }
    s.set_value(doc, [&v[..start], b"@test", &v[end..]].concat());
    Some(())
}

fn has_test_tag(doc: &[u8]) -> bool {
    static TEST: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?m)^[\t ]*(?:/\*\*|\*)?[\t ]*@test(?:\s|\*/)").expect("valid")
    });
    TEST.is_match(doc)
}

/// "#[Test]" stands before the method.
fn has_test_attribute(s: &Stream, function: usize) -> bool {
    const MODIFIERS: &[&[u8]] = &[
        b"public",
        b"protected",
        b"private",
        b"final",
        b"abstract",
        b"static",
    ];
    let mut before = s.prev_meaningful(function);
    while let Some(i) = before.filter(|_| s.is_any_keyword(before, MODIFIERS)) {
        before = s.prev_meaningful(i);
    }
    while let Some(end) = before
        && let Some(start) = s.attribute_start_of(end)
    {
        if has_test_name(s, start, end) {
            return true;
        }
        before = s.prev_meaningful(start);
    }
    false
}

/// One of the attributes in the group start..end is PHPUnit's Test.
fn has_test_name(s: &Stream, start: usize, end: usize) -> bool {
    let mut name = Vec::new();
    let mut i = start + 1;
    while i <= end {
        if i == end || s.is_any_punct(Some(i), &[b",", b"("]) {
            let full = resolve(s, start, &name).to_ascii_lowercase();
            if full == br"\phpunit\framework\attributes\test" {
                return true;
            }
            name.clear();
            if s.is_punct(Some(i), b"(") {
                i = s.match_forward(i).unwrap_or(end);
            }
        } else if !s.at(i).is_trivia() {
            name.extend_from_slice(&s.at(i).value);
        }
        i += 1;
    }
    false
}
