use crate::calls::{ident, punct};
use crate::doc_lines::{annotations, split_lines};
use crate::doc_types::tag_of;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{doc_comment_place, fix_test_bodies};
use crate::stream::Stream;
use crate::tagged_comments::find;
use crate::token::{Kind, Token};

/// Replaces the annotation "@doesNotPerformAssertions" with a call of
/// "$this->expectNotToPerformAssertions();" in the test.
#[derive(Default)]
pub struct PhpUnitDoesNotPerformAssertionsAnnotation {}

impl Fixer for PhpUnitDoesNotPerformAssertionsAnnotation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitDoesNotPerformAssertionsAnnotationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitDoesNotPerformAssertionsAnnotationFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_test_bodies(s, |s, open, close| {
            let mut changed = false;
            // inserted last, so that the calls in nested classes do not count for the outer test
            let mut calls = Vec::new();
            let mut i = close;
            while i > open + 1 {
                i -= 1;
                let Some((doc, brace)) = annotated_method(s, i) else {
                    continue;
                };
                let Some(text) = without_annotation(&s.at(doc).value) else {
                    continue;
                };
                s.set_value(doc, text);
                changed = true;
                if !expects_no_assertions(s, brace) {
                    let indent = s.detect_indent(doc);
                    calls.push((brace + 1, create_call(s, brace, &indent)));
                }
                i = doc;
            }
            for (at, call) in calls {
                s.insert_slice_at(at, call);
            }
            changed
        })
    }
}

/// The doc comment and the "{" of the method whose "function" is at i. Static
/// methods have no "$this" to call.
fn annotated_method(s: &Stream, i: usize) -> Option<(usize, usize)> {
    const MODIFIERS: &[&[u8]] = &[b"public", b"protected", b"private", b"final", b"abstract"];
    if !s.is_keyword(Some(i), b"function") {
        return None;
    }
    let mut name = s.next_meaningful(i);
    if s.is_punct(name, b"&") {
        name = name.and_then(|and| s.next_meaningful(and));
    }
    let brace = s.next_punct(i, &[b";", b"{"])?;
    if s.is_punct(name, b"(") || !s.is_punct(Some(brace), b"{") {
        return None;
    }
    let mut before = s.prev_meaningful(i);
    while let Some(modifier) = before.filter(|_| s.is_any_keyword(before, MODIFIERS)) {
        before = s.prev_meaningful(modifier);
    }
    if s.is_keyword(before, b"static") {
        return None;
    }
    let doc = doc_comment_place(s, i).filter(|&doc| s.kind(doc) == Kind::DocComment)?;
    Some((doc, brace))
}

/// The doc comment without the annotation; None when it has none.
fn without_annotation(doc: &[u8]) -> Option<Vec<u8>> {
    let mut lines = split_lines(doc);
    let mut is_found = false;
    for annotation in annotations(&lines) {
        if tag_of(&lines[annotation.start]) != b"doesNotPerformAssertions" {
            continue;
        }
        is_found = true;
        for line in &mut lines[annotation.start..=annotation.end] {
            *line = without_text(line);
        }
    }
    let text = lines.concat();
    is_found.then(|| match text.is_empty() {
        true => b"/** */".to_vec(),
        false => text,
    })
}

/// What stays of the line of an annotation: the start or the end of the comment.
fn without_text(line: &[u8]) -> Vec<u8> {
    let indent = line.len() - line.trim_ascii_start().len();
    let opens = line[indent..].starts_with(b"/**");
    let end = line.windows(2).rposition(|part| part == b"*/");
    match end {
        None if opens => {
            let line_break = find(line, 0, b"\n").unwrap_or(line.len());
            [&line[..indent + 3], &line[line_break..]].concat()
        }
        Some(end) if !opens => [&line[..indent], &line[end..]].concat(),
        _ => Vec::new(),
    }
}

fn expects_no_assertions(s: &Stream, brace: usize) -> bool {
    let close = s.match_forward(brace).unwrap_or(s.len());
    s.tokens()[brace..close].iter().any(|t| {
        t.kind == Kind::Ident
            && t.value
                .eq_ignore_ascii_case(b"expectNotToPerformAssertions")
    })
}

/// The tokens to insert after the "{"; adjusts the space that follows it.
fn create_call(s: &mut Stream, brace: usize, indent: &[u8]) -> Vec<Token> {
    let body_indent = [b"\n", indent, s.indent().as_bytes()].concat();
    let next = s.at(brace + 1);
    let has_space = next.kind == Kind::Whitespace;
    let separator = if s.is_punct(s.next_non_whitespace(brace), b"}") {
        [b"\n", indent].concat()
    } else if has_space && next.value.contains(&b'\n') {
        [b"\n", next.value.as_slice()].concat()
    } else {
        [b"\n", body_indent.as_slice()].concat()
    };
    let mut call = vec![
        Token::new(Kind::Whitespace, body_indent),
        Token::new(Kind::Variable, b"$this"),
        punct(b"->"),
        ident(b"expectNotToPerformAssertions"),
        punct(b"("),
        punct(b")"),
        punct(b";"),
    ];
    if has_space {
        s.set_value(brace + 1, separator);
    } else {
        call.push(Token::new(Kind::Whitespace, separator));
    }
    call
}
