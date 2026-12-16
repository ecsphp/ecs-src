use crate::doc_lines::split_lines;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{doc_comment_place, test_bodies};
use crate::stream::Stream;
use crate::tagged_comments::{ends_word, find};
use crate::token::Kind;

/// Marks tests with the prefix "test" in place of "@test".
pub struct PhpUnitTestAnnotation;

impl Fixer for PhpUnitTestAnnotation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestAnnotationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitTestAnnotationFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (open, close) in test_bodies(s).into_iter().rev() {
            changed |= prefix_tests(s, open, close);
        }
        changed
    }
}

const TAG: &[u8] = b" @test";

fn prefix_tests(s: &mut Stream, open: usize, close: usize) -> bool {
    let methods: Vec<(usize, usize)> = (open..close)
        .filter(|&i| s.is_keyword(Some(i), b"function"))
        .filter_map(|i| Some((i, s.next_meaningful(i)?)))
        .filter(|&(_, name)| s.kind(name) == Kind::Ident)
        .collect();
    let mut names: Vec<Vec<u8>> = methods
        .iter()
        .map(|&(_, name)| s.at(name).value.to_ascii_lowercase())
        .collect();
    let mut changed = false;
    let mut tests = Vec::new();
    let mut kept = Vec::new();
    for &(method, name) in &methods {
        let old = &s.at(name).value;
        let doc = doc_comment(s, method);
        if old.starts_with(b"test") {
            tests.extend(doc);
            continue;
        }
        let new = with_prefix(old).to_ascii_lowercase();
        let has_tag = doc.is_some_and(|doc| !tags(&s.at(doc).value, &TAG[1..]).is_empty());
        if !has_tag || names.contains(&new) || is_used(s, old) {
            kept.push(old.clone());
        } else {
            names.push(new);
            tests.extend(doc);
            let new = with_prefix(old);
            s.set_value(name, new);
            changed = true;
        }
    }
    for doc in tests {
        let v = without_tag(&s.at(doc).value, &kept);
        if v != s.at(doc).value {
            s.set_value(doc, v);
            changed = true;
        }
    }
    changed
}

/// The doc comment of the method, unless it is static.
fn doc_comment(s: &Stream, method: usize) -> Option<usize> {
    doc_comment_place(s, method)
        .filter(|&i| s.kind(i) == Kind::DocComment)
        .filter(|&i| !(i..method).any(|j| s.is_keyword(Some(j), b"static")))
}

/// A call or a string, like in "#[Depends('foo')]", names the method.
fn is_used(s: &Stream, name: &[u8]) -> bool {
    s.tokens().iter().enumerate().any(|(i, t)| match t.kind {
        Kind::Ident => {
            t.value.eq_ignore_ascii_case(name)
                && s.is_any_punct(s.prev_meaningful(i), &[b"->", b"?->", b"::"])
        }
        Kind::String => {
            let v = t.value.as_slice();
            v.len() == name.len() + 2 && v[1..=name.len()].eq_ignore_ascii_case(name)
        }
        _ => false,
    })
}

fn with_prefix(name: &[u8]) -> Vec<u8> {
    let mut new = [b"test", name].concat();
    new[4].make_ascii_uppercase();
    new
}

/// Where the tag starts, not as a part of a longer one.
fn tags(v: &[u8], tag: &[u8]) -> Vec<usize> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = find(v, from, tag) {
        from = at + tag.len();
        if ends_word(v, from) {
            found.push(at);
        }
    }
    found
}

/// Drops "@test", and prefixes what "@depends" names unless it keeps its name.
fn without_tag(doc: &[u8], kept: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::with_capacity(doc.len());
    for mut line in split_lines(doc) {
        for at in tags(&line, TAG).into_iter().rev() {
            line.drain(at..at + TAG.len());
        }
        if let Some(at) = find(&line, 0, b"@depends") {
            let rest = &line[at + b"@depends".len()..];
            let start = line.len() - rest.len() + rest.iter().take_while(|&&c| c == b' ').count();
            let rest = &line[start..];
            let len = rest
                .iter()
                .take_while(|&&c| c == b'_' || c >= 0x80 || c.is_ascii_alphanumeric())
                .count();
            let name = &rest[..len];
            let is_of_class = len > 0 && !matches!(rest.get(len), Some(b' ' | b':' | b'\\'));
            if is_of_class && !name.starts_with(b"test") && !kept.iter().any(|n| n == name) {
                line = [&line[..start], &with_prefix(name), &rest[len..]].concat();
            }
        }
        out.extend(line);
    }
    out
}
