//! PHPUnit test classes and their annotations.

use crate::doc_lines::{annotations, split_lines, tag_name};
use crate::json::Value;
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

/// The "{" and "}" of the test classes.
pub fn test_bodies(s: &Stream) -> Vec<(usize, usize)> {
    test_classes(s)
        .into_iter()
        .filter_map(|class| {
            let open = s.next_punct(class, &[b"{"])?;
            Some((open, s.match_forward(open)?))
        })
        .collect()
}

/// Runs fix on the "{" and "}" of each test class, the last class first. One
/// nested in another can change where the outer one ends.
pub fn fix_test_bodies(
    s: &mut Stream,
    mut fix: impl FnMut(&mut Stream, usize, usize) -> bool,
) -> bool {
    let mut changed = false;
    for (open, _) in test_bodies(s).into_iter().rev() {
        if let Some(close) = s.match_forward(open) {
            changed |= fix(s, open, close);
        }
    }
    changed
}

/// The name at i is called like $this->name(), self::name() or static::name().
pub fn is_own_call(s: &Stream, i: usize) -> bool {
    let operator = s
        .prev_meaningful(i)
        .filter(|&p| s.is_any_punct(Some(p), &[b"->", b"?->", b"::"]));
    let Some(object) = operator.and_then(|operator| s.prev_meaningful(operator)) else {
        return false;
    };
    let t = s.at(object);
    let is_own = match t.kind {
        Kind::Variable => t.value.eq_ignore_ascii_case(b"$this"),
        Kind::Ident => t.value.eq_ignore_ascii_case(b"self"),
        _ => s.is_keyword(Some(object), b"static"),
    };
    is_own && s.is_punct(s.next_meaningful(i), b"(")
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
        .flat_map(|t| t.value.to_vec())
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
    let is_prevented = attributes_until(s, before).iter().any(|name| {
        preventing_attributes
            .iter()
            .any(|other| other.eq_ignore_ascii_case(name))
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

/// The names in the attribute that ends at last and in the ones before it.
pub fn attributes_until(s: &Stream, last: Option<usize>) -> Vec<Vec<u8>> {
    let mut names = Vec::new();
    let mut end = last;
    while let Some((start, close)) = end.and_then(|i| Some((s.attribute_start_of(i)?, i))) {
        names.extend(attribute_names(s, start, close));
        end = s.prev_meaningful(start);
    }
    names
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
pub fn create_doc_comment(s: &mut Stream, place: usize, annotation: &[u8]) {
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
    // PHP's "<?php" owns the blank or line break after it
    let owner = at.checked_sub(2).filter(|&p| {
        let space = s.at(at - 1);
        s.kind(p) == Kind::OpenTag
            && space.kind == Kind::Whitespace
            && matches!(space.value.as_slice(), b"\n" | b"\r\n" | b" " | b"\t")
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

/// A data provider that a test method names.
pub struct ProviderName {
    /// The doc comment, or the string in the attribute
    pub token: usize,
    /// Where the tag starts in the doc comment
    pub offset: usize,
    pub name: Vec<u8>,
}

/// A data provider method of a test class.
pub struct Provider {
    pub name: usize,
    /// The tokens that name it, see ProviderName
    pub usages: Vec<usize>,
}

/// The data providers in the class body open..close, in source order.
pub fn providers(s: &Stream, open: usize, close: usize) -> Vec<Provider> {
    let methods: Vec<usize> = (open..close)
        .filter(|&i| s.is_keyword(Some(i), b"function"))
        .filter_map(|i| s.next_non_whitespace(i))
        .filter(|&name| s.kind(name) == Kind::Ident)
        .collect();
    let mut out: Vec<Provider> = Vec::new();
    for &test in &methods {
        for usage in provider_names(s, test) {
            let method = methods
                .iter()
                .rfind(|&&m| s.at(m).value.eq_ignore_ascii_case(&usage.name));
            let Some(&name) = method else {
                continue;
            };
            match out.iter_mut().find(|provider| provider.name == name) {
                Some(provider) => provider.usages.push(usage.token),
                None => out.push(Provider {
                    name,
                    usages: vec![usage.token],
                }),
            }
        }
    }
    out.sort_by_key(|provider| provider.name);
    out
}

/// The providers that attributes and the doc comment of the method name.
pub fn provider_names(s: &Stream, method: usize) -> Vec<ProviderName> {
    let mut out = Vec::new();
    let mut doc = None;
    for i in (0..method).rev() {
        if s.is_any_punct(Some(i), &[b";", b"{", b"}"]) || s.kind(i) == Kind::OpenTag {
            break;
        }
        if s.kind(i) == Kind::DocComment {
            doc = Some(i);
        } else if s.at(i).is(Kind::Ident, b"DataProvider")
            && let Some(open) = s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"("))
            && let Some(name) = s.next_meaningful(open).filter(|&n| s.at(n).is_literal())
            && s.is_punct(s.next_meaningful(name), b")")
        {
            let v = &s.at(name).value;
            out.push(ProviderName {
                token: name,
                offset: 0,
                name: v[1..v.len().max(2) - 1].to_vec(),
            });
        }
    }
    if let Some(doc) = doc {
        let tags = provider_tags(&s.at(doc).value);
        out.extend(tags.into_iter().map(|(offset, name)| ProviderName {
            token: doc,
            offset,
            name,
        }));
    }
    out
}

fn provider_tags(doc: &[u8]) -> Vec<(usize, Vec<u8>)> {
    const TAG: &[u8] = b"@dataProvider";
    let tags = (0..doc.len()).filter(|&at| doc[at..].starts_with(TAG));
    tags.filter_map(|at| {
        let rest = &doc[at + TAG.len()..];
        let space = rest
            .iter()
            .take_while(|c| matches!(c, b' ' | b'\t'))
            .count();
        let is_name = |c: &&u8| **c >= 0x80 || **c == b'_' || c.is_ascii_alphanumeric();
        let len = rest[space..].iter().take_while(is_name).count();
        let name = &rest[space..space + len];
        // "Other::provider" names no method of this class
        let is_local = !rest[space + len..].starts_with(b"::");
        (space > 0 && len > 0 && is_local).then(|| (at, name.to_vec()))
    })
    .collect()
}

/// The "target" option allows what came in the version of PHPUnit; it is the
/// newest one by default.
pub fn targets(options: &Value, major: u32, minor: u32) -> bool {
    let target = options.get("target").and_then(Value::as_str);
    let version = target.and_then(|target| {
        let (target_major, target_minor) = target.split_once('.')?;
        Some((target_major.parse().ok()?, target_minor.parse().ok()?))
    });
    version.is_none_or(|version: (u32, u32)| version >= (major, minor))
}
