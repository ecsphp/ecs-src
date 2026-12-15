//! PHPUnit test classes and their annotations.

use crate::doc_lines::{annotations, split_lines, tag_name};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// The "class" keywords of the test classes.
pub fn test_classes(s: &Stream) -> Vec<usize> {
    (0..s.len()).filter(|&i| is_test_class(s, i)).collect()
}

fn is_test_class(s: &Stream, class: usize) -> bool {
    if !s.is_keyword(Some(class), b"class") {
        return false;
    }
    let Some(open) = s
        .next_punct(class, &[b"{"])
        .filter(|&open| s.match_forward(open).is_some())
    else {
        return false;
    };
    let is_named = |i: usize, with_interface: bool| {
        let name = s.at(i).value.as_slice();
        let name = name
            .strip_suffix(b"Interface")
            .filter(|_| with_interface)
            .unwrap_or(name);
        s.kind(i) == Kind::Ident && (name.ends_with(b"Test") || name.ends_with(b"TestCase"))
    };
    (class..open).any(|i| s.is_keyword(Some(i), b"extends"))
        && (s.next_meaningful(class).is_some_and(|n| is_named(n, false))
            || (class..open).any(|i| is_named(i, true)))
}

/// The class at i is declared with the modifier.
pub fn has_modifier(s: &Stream, class: usize, modifier: &[u8]) -> bool {
    let mut i = class;
    while let Some(p) = s
        .prev_meaningful(i)
        .filter(|&p| s.is_any_keyword(Some(p), &[b"final", b"abstract", b"readonly"]))
    {
        if s.is_keyword(Some(p), modifier) {
            return true;
        }
        i = p;
    }
    false
}

/// Short names of the attributes in the group start..=end.
pub fn attribute_names(s: &Stream, start: usize, end: usize) -> Vec<Vec<u8>> {
    let text: Vec<u8> = s.tokens()[start + 1..end]
        .iter()
        .flat_map(|t| t.value.clone())
        .collect();
    text.split(|&c| c == b',')
        .map(|part| {
            let name = part.split(|&c| c == b'(').next().unwrap_or(part);
            let short = name.rsplit(|&c| c == b'\\').next().unwrap_or(name);
            short.trim_ascii().to_vec()
        })
        .collect()
}

/// The doc comment of the class or method at i, or the token a new one goes after.
pub fn doc_comment_place(s: &Stream, mut i: usize) -> Option<usize> {
    loop {
        i = s.prev_non_whitespace(i)?;
        if s.kind(i) == Kind::AttributeEnd {
            i = s.attribute_start_of(i)?;
            continue;
        }
        let is_modifier = s.is_any_keyword(
            Some(i),
            &[
                b"public",
                b"protected",
                b"private",
                b"final",
                b"abstract",
                b"readonly",
                b"static",
            ],
        );
        if s.kind(i) != Kind::Comment && !is_modifier {
            return Some(i);
        }
    }
}

/// Annotates the test class, unless it has one of the tags or attributes.
pub fn annotate_class(
    s: &mut Stream,
    class: usize,
    annotation: &[u8],
    preventing_tags: &[&[u8]],
    preventing_attributes: &[&[u8]],
) -> bool {
    let mut before = s.prev_meaningful(class);
    while let Some(p) = before.filter(|_| s.is_any_keyword(before, &[b"final", b"readonly"])) {
        before = s.prev_meaningful(p);
    }
    let is_prevented = before
        .and_then(|end| Some((s.attribute_start_of(end)?, end)))
        .is_some_and(|(start, end)| {
            attribute_names(s, start, end).iter().any(|name| {
                preventing_attributes
                    .iter()
                    .any(|other| other.eq_ignore_ascii_case(name))
            })
        });
    if is_prevented {
        return false;
    }
    let Some(place) = doc_comment_place(s, class) else {
        return false;
    };
    if s.kind(place) == Kind::DocComment {
        return add_annotation(s, place, annotation, preventing_tags);
    }
    create_doc_comment(s, place, annotation);
    true
}

fn add_annotation(
    s: &mut Stream,
    doc: usize,
    annotation: &[u8],
    preventing_tags: &[&[u8]],
) -> bool {
    let mut lines = split_lines(&s.at(doc).value);
    let has_tag = |tag: &[u8]| {
        annotations(&lines)
            .iter()
            .any(|a| tag_name(&lines[a.start..=a.end]) == tag)
    };
    if preventing_tags.iter().any(|tag| has_tag(tag)) {
        return false;
    }
    if lines.len() == 1 {
        let indent = s
            .next_non_whitespace(doc)
            .map(|next| s.detect_indent(next))
            .unwrap_or_default();
        let content = single_line_content(&lines[0]);
        let gap: &[u8] = if content.is_empty() { b"" } else { b" " };
        lines = vec![
            b"/**\n".to_vec(),
            [&indent, &b" *"[..], gap, &content, b"\n"].concat(),
            [&indent, &b" */"[..]].concat(),
        ];
    }
    let line = [&s.detect_indent(doc), &b" * @"[..], annotation, b"\n"].concat();
    lines.insert(lines.len() - 1, line);
    s.set_value(doc, lines.concat());
    true
}

/// The text of "/** text */".
fn single_line_content(line: &[u8]) -> Vec<u8> {
    let text = line.strip_prefix(b"/**").unwrap_or(line);
    let text = text.strip_suffix(b"*/").unwrap_or(text);
    text.trim_ascii().to_vec()
}

/// Adds a doc comment before the first meaningful token after place.
fn create_doc_comment(s: &mut Stream, place: usize, annotation: &[u8]) {
    let Some(next) = s.next_non_whitespace(place) else {
        return;
    };
    let indent = s.detect_indent(next);
    let Some(at) = s.next_meaningful(place) else {
        return;
    };
    let doc = [
        b"/**\n",
        indent.as_slice(),
        b" * @",
        annotation,
        b"\n",
        &indent,
        b" */",
    ]
    .concat();
    // PHP's "<?php" owns the line break after it, and a line comment its own
    let owner = at.checked_sub(2).filter(|&p| {
        s.at(at - 1).is(Kind::Whitespace, b"\n")
            && (s.kind(p) == Kind::OpenTag || s.at(p).is_line_comment())
    });
    let gap = if owner.is_none() && s.kind(at - 1) == Kind::Whitespace {
        None
    } else {
        let is_after_tag = s.kind(owner.unwrap_or(at - 1)) == Kind::OpenTag;
        let breaks: &[u8] = if is_after_tag { b"\n" } else { b"\n\n" };
        Some([breaks, &s.detect_indent(owner.unwrap_or(at))].concat())
    };
    let mut tokens: Vec<Token> = gap
        .map(|gap| Token::new(Kind::Whitespace, gap))
        .into_iter()
        .collect();
    tokens.push(Token::new(Kind::DocComment, doc));
    tokens.push(Token::new(Kind::Whitespace, [&b"\n"[..], &indent].concat()));
    s.insert_slice_at(at, tokens);
}
