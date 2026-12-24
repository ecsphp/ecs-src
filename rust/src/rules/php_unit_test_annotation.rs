use crate::doc_lines::{annotations, split_lines};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::{create_doc_comment, doc_comment_place, fix_test_bodies};
use crate::stream::Stream;
use crate::tagged_comments::{ends_word, find};
use crate::token::{Kind, Token};

/// Marks tests with the prefix "test" in place of "@test", or with style
/// "annotation" the other way round.
#[derive(Clone, Copy, Default)]
pub struct PhpUnitTestAnnotation {
    pub annotation: bool,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(style) = options.get("style").and_then(Value::as_str) {
            f.annotation = style == "annotation";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.annotation {
            return fix_test_bodies(s, annotate_tests);
        }
        fix_test_bodies(s, |s, open, close| {
            let mut changed = false;
            changed |= prefix_tests(s, open, close);
            changed
        })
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
            kept.push(old.to_vec());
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

fn annotate_tests(s: &mut Stream, open: usize, close: usize) -> bool {
    let mut changed = false;
    for i in (open + 1..close).rev() {
        if !is_test_method(s, i) {
            continue;
        }
        let Some(name) = s.next_meaningful(i) else {
            continue;
        };
        let place = annotation_place(s, i);
        let old = s.at(name).value.to_vec();
        let is_annotated = place.is_some_and(|doc| has_test_tag_after_star(&s.at(doc).value));
        if old.starts_with(b"test") && !is_annotated {
            let new = without_prefix(&old);
            changed |= new != old;
            s.set(name, Token::new(Kind::Ident, new));
        }
        let Some(doc) = place else {
            continue;
        };
        if s.kind(doc) != Kind::DocComment {
            create_doc_comment(s, doc, b"test");
            changed = true;
            continue;
        }
        let has_test = contains_test(&s.at(doc).value);
        let mut lines = annotation_lines(s, doc, split_lines(&s.at(doc).value), has_test);
        if !has_test {
            let indent = s.detect_indent(doc);
            let tag = [&indent[..], b" *\n", &indent, b" * @test\n"].concat();
            lines.insert(lines.len() - 1, tag);
        }
        let v = lines.concat();
        if v != s.at(doc).value {
            s.set_value(doc, v);
            changed = true;
        }
    }
    changed
}

fn is_test_method(s: &Stream, i: usize) -> bool {
    if !s.is_keyword(Some(i), b"function") {
        return false;
    }
    let mut next = s.next_meaningful(i);
    if s.is_punct(next, b"&") {
        next = next.and_then(|and| s.next_meaningful(and));
    }
    if s.is_punct(next, b"(") {
        return false;
    }
    let Some(name) = s.next_meaningful(i) else {
        return false;
    };
    s.at(name).value.starts_with(b"test")
        || annotation_place(s, i).is_some_and(|doc| {
            s.kind(doc) == Kind::DocComment && find(&s.at(doc).value, 0, b"@test").is_some()
        })
}

/// Like doc_comment_place, but "static" is no modifier here.
fn annotation_place(s: &Stream, mut i: usize) -> Option<usize> {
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
            ],
        );
        if s.kind(i) != Kind::Comment && !is_modifier {
            return Some(i);
        }
    }
}

fn is_doc_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// "@test" after a "*" and space.
fn has_test_tag_after_star(v: &[u8]) -> bool {
    (0..v.len()).filter(|&k| v[k] == b'*').any(|k| {
        let j = k + 1 + v[k + 1..].iter().take_while(|&&c| is_doc_space(c)).count();
        j > k + 1
            && v[j..].starts_with(b"@test")
            && v.get(j + 5)
                .is_none_or(|&c| c != b'_' && !c.is_ascii_alphanumeric())
    })
}

fn without_prefix(name: &[u8]) -> Vec<u8> {
    let mut rest = name;
    if name.len() > 4
        && name.starts_with(b"test")
        && (name[4] == b'_' || name[4].is_ascii_uppercase())
    {
        rest = &name[4..];
        rest = rest.strip_prefix(b"_").unwrap_or(rest);
    }
    if rest.is_empty() {
        return name.to_vec();
    }
    let mut new = rest.to_vec();
    new[0].make_ascii_lowercase();
    new
}

/// The doc comment has a "@test" annotation.
fn contains_test(doc: &[u8]) -> bool {
    let lines = split_lines(doc);
    annotations(&lines)
        .iter()
        .any(|a| line_tag(&lines[a.start]) == b"test")
}

fn line_tag(line: &[u8]) -> &[u8] {
    for k in (0..line.len()).filter(|&k| line[k] == b'@') {
        let len = line[k + 1..]
            .iter()
            .take_while(|&&c| c == b'_' || c == b'-' || c.is_ascii_alphanumeric())
            .count();
        let end = k + 1 + len;
        if len > 0 && line.get(end).is_none_or(|&c| is_doc_space(c)) {
            return &line[k + 1..end];
        }
    }
    b"other"
}

/// Splits a single-line doc comment that needs the tag, and drops the prefix
/// of what "@depends" names.
fn annotation_lines(
    s: &Stream,
    doc: usize,
    mut lines: Vec<Vec<u8>>,
    has_test: bool,
) -> Vec<Vec<u8>> {
    let is_single = |line: &[u8]| find(line, 0, b"/**").is_some() && find(line, 0, b"*/").is_some();
    if !has_test && lines.iter().any(|line| is_single(line)) {
        let content = single_line_entry(&lines[0]);
        let indent = s
            .next_non_whitespace(doc)
            .map(|next| s.detect_indent(next))
            .unwrap_or_default();
        lines = vec![
            b"/**\n".to_vec(),
            [&indent[..], b" * ", &content, b"\n"].concat(),
            [&indent[..], b" */"].concat(),
        ];
    }
    for line in &mut lines {
        if find(line, 0, b"@depends").is_none() {
            continue;
        }
        let tag = line
            .windows(8)
            .position(|w| w.eq_ignore_ascii_case(b"@depends"))
            .unwrap_or(0);
        let start = (tag + 8).min(line.len());
        let start = start + line[start..].iter().take_while(|&&c| c == b' ').count();
        if line[start..].starts_with(b"test") {
            let name = without_prefix(&line[start..]);
            line.truncate(start);
            line.extend(name);
        }
    }
    lines
}

/// The text of "/** text */".
fn single_line_entry(line: &[u8]) -> Vec<u8> {
    let b: Vec<u8> = replace_all(line, b"*/", b"");
    let is_trimmed = |c: &u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0 | 0x0b);
    let start = b.iter().position(|c| !is_trimmed(c)).unwrap_or(b.len());
    let end = b
        .iter()
        .rposition(|c| !is_trimmed(c))
        .map_or(start, |e| e + 1);
    let b = &b[start..end];
    let at = |k: isize| {
        usize::try_from(k)
            .ok()
            .and_then(|k| b.get(k))
            .copied()
            .unwrap_or(0)
    };
    let mut i = b.len() as isize;
    loop {
        i -= 1;
        if i < 0 || at(i) == b'*' || at(i - 1) == b'*' || at(i - 2) == b'/' {
            break;
        }
    }
    if at(i) == b' ' {
        i += 1;
    }
    b[i.max(0) as usize..].to_vec()
}

fn replace_all(v: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        if v[i..].starts_with(from) {
            out.extend_from_slice(to);
            i += from.len();
        } else {
            out.push(v[i]);
            i += 1;
        }
    }
    out
}
