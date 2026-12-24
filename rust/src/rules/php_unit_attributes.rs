use crate::doc_lines::{annotations, split_lines, tag_name};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::imports::{Import, Imports};
use crate::json::Value;
use crate::lexer::lex;
use crate::phpunit::{doc_comment_place, test_classes};
use crate::stream::Stream;
use crate::tagged_comments::find;
use crate::text::is_space;
use crate::token::{Kind, Token};

/// Replaces PHPUnit annotations with attributes, or with keep_annotations
/// adds the attributes to them.
#[derive(Clone, Copy, Default)]
pub struct PhpUnitAttributes {
    pub keep_annotations: bool,
}

impl Fixer for PhpUnitAttributes {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitAttributesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitAttributesFixer.php")
    }

    fn priority(&self) -> i32 {
        8
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("keep_annotations").and_then(Value::as_bool) {
            f.keep_annotations = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let classes = test_classes(s);
        if classes.is_empty() {
            return false;
        }
        let imports = Imports::find(s).parse(s);
        let mut changed = false;
        for class in classes.into_iter().rev() {
            let Some(close) = s
                .next_punct(class, &[b"{"])
                .and_then(|open| s.match_forward(open))
            else {
                continue;
            };
            let doc = doc_comment_place(s, class).filter(|&i| s.kind(i) == Kind::DocComment);
            for i in (doc.unwrap_or(class)..close).rev() {
                if s.kind(i) == Kind::DocComment {
                    changed |= convert(s, i, &imports, self.keep_annotations);
                }
            }
        }
        changed
    }
}

/// Converts the annotations in the doc comment.
fn convert(s: &mut Stream, doc: usize, imports: &[Import], keep_annotations: bool) -> bool {
    let Some(is_class) = documents_class(s, doc) else {
        return false;
    };
    let has_attributes = s
        .next_meaningful(doc)
        .is_some_and(|i| s.kind(i) == Kind::AttributeStart);
    let mut lines = split_lines(&s.at(doc).value);
    // whether a tag had an attribute before
    let mut seen: Vec<(Vec<u8>, bool)> = Vec::new();
    let mut changed = false;
    let mut inserted = false;
    for annotation in annotations(&lines).into_iter().rev() {
        let annotated = &mut lines[annotation.start..=annotation.end];
        let tag = tag_name(annotated);
        // like PHP-CS-Fixer, which takes a class with attributes for a method
        let is_kept = CLASS_TAGS.contains(&tag.as_slice()) && (!is_class || has_attributes);
        if is_kept || is_class && METHOD_TAGS.contains(&tag.as_slice()) {
            continue;
        }
        let attributes = attributes(&tag, &annotated.concat()).unwrap_or_default();
        let Some(first) = attributes.first() else {
            continue;
        };
        let has_attribute = match seen.iter().find(|(name, _)| *name == tag) {
            Some(&(_, has_attribute)) => has_attribute,
            None => {
                let has_attribute = has_attribute(s, doc, first.name, imports);
                seen.push((tag, has_attribute));
                has_attribute
            }
        };
        if !has_attribute {
            insert(s, doc, &attributes);
            inserted = true;
        }
        if keep_annotations {
            continue;
        }
        for line in annotated {
            *line = without_text(line);
        }
        changed = true;
    }
    let text = lines.concat();
    if changed && text.is_empty() {
        s.clear_and_merge_space(doc);
    } else if changed {
        s.set_value(doc, text);
    }
    changed || inserted
}

/// Whether the doc comment is of a class; None when it is not of a method either.
fn documents_class(s: &Stream, doc: usize) -> Option<bool> {
    let modifiers: &[&[u8]] = &[
        b"abstract",
        b"final",
        b"readonly",
        b"private",
        b"protected",
        b"public",
        b"static",
    ];
    let mut next = s.next_meaningful(doc)?;
    loop {
        if s.kind(next) == Kind::AttributeStart {
            next = s.attribute_end(next)?;
        } else if s.is_keyword(Some(next), b"class") {
            return Some(true);
        } else if s.is_keyword(Some(next), b"function") {
            return Some(false);
        } else if !s.is_any_keyword(Some(next), modifiers) {
            return None;
        }
        next = s.next_meaningful(next)?;
    }
}

const CLASS_TAGS: &[&[u8]] = &[
    b"covers",
    b"large",
    b"medium",
    b"runTestsInSeparateProcesses",
    b"small",
    b"uses",
];

const METHOD_TAGS: &[&[u8]] = &[
    b"after",
    b"afterClass",
    b"before",
    b"beforeClass",
    b"dataProvider",
    b"depends",
    b"postCondition",
    b"preCondition",
    b"runInSeparateProcess",
    b"test",
    b"testWith",
];

/// An attribute in the namespace of PHPUnit's attributes.
struct Attribute {
    name: &'static [u8],
    arguments: Vec<Vec<u8>>,
}

const NAMESPACE: &[u8] = b"PHPUnit\\Framework\\Attributes\\";

fn one(name: &'static [u8], arguments: Vec<Vec<u8>>) -> Option<Vec<Attribute>> {
    Some(vec![Attribute { name, arguments }])
}

/// The attributes for the annotation; None when it has no valid ones.
fn attributes(tag: &[u8], text: &[u8]) -> Option<Vec<Attribute>> {
    let flag = |name| one(name, Vec::new());
    let switch = |name| {
        let value: &[u8] = match words(text, tag)?.0 {
            b"enabled" => b"true",
            b"disabled" => b"false",
            _ => return None,
        };
        one(name, vec![value.to_vec()])
    };
    let string = |name| one(name, vec![quoted(rest_of_line(text, tag)?)]);
    match tag {
        b"after" => flag(b"After"),
        b"afterClass" => flag(b"AfterClass"),
        b"before" => flag(b"Before"),
        b"beforeClass" => flag(b"BeforeClass"),
        b"coversNothing" => flag(b"CoversNothing"),
        b"doesNotPerformAssertions" => flag(b"DoesNotPerformAssertions"),
        b"large" => flag(b"Large"),
        b"medium" => flag(b"Medium"),
        b"runInSeparateProcess" => flag(b"RunInSeparateProcess"),
        b"runTestsInSeparateProcesses" => flag(b"RunTestsInSeparateProcesses"),
        b"small" => flag(b"Small"),
        b"test" => flag(b"Test"),
        b"preCondition" => flag(b"PreCondition"),
        b"postCondition" => flag(b"PostCondition"),
        b"group" => string(b"Group"),
        b"testDox" => string(b"TestDox"),
        b"ticket" => string(b"Ticket"),
        b"backupGlobals" => switch(b"BackupGlobals"),
        b"backupStaticAttributes" => switch(b"BackupStaticProperties"),
        b"preserveGlobalState" => switch(b"PreserveGlobalState"),
        b"covers" => covers(words(text, tag)?.0),
        b"dataProvider" => data_provider(words(text, tag)?.0),
        b"depends" => depends(words(text, tag)?),
        b"requires" => requires(words(text, tag)?),
        b"testWith" => test_with(text),
        b"uses" => uses(words(text, tag)?.0),
        _ => None,
    }
}

fn covers(what: &[u8]) -> Option<Vec<Attribute>> {
    match split_member(what) {
        None if what.ends_with(b"Trait") => one(b"CoversTrait", vec![class_constant(what)?]),
        None => one(b"CoversClass", vec![class_constant(what)?]),
        Some((b"", function)) => one(b"CoversFunction", vec![quoted(function)]),
        Some((_, b"")) => None,
        Some((class, method)) => one(
            b"CoversMethod",
            vec![class_constant(class)?, quoted(method)],
        ),
    }
}

fn data_provider(what: &[u8]) -> Option<Vec<Attribute>> {
    let is_end = |c: &u8| matches!(c, b' ' | b'(' | b')' | b'\n' | b'\r' | b'\t');
    let method = |name: &[u8]| {
        let end = name.iter().rposition(|c| !is_end(c)).map_or(0, |p| p + 1);
        quoted(&name[..end])
    };
    match split_member(what) {
        Some((class, name)) => one(
            b"DataProviderExternal",
            vec![class_constant(class)?, method(name)],
        ),
        None => one(b"DataProvider", vec![method(what)]),
    }
}

fn depends((first, second, _): Words) -> Option<Vec<Attribute>> {
    let (what, clone) = match first {
        b"clone" if !second.is_empty() => (second, 1),
        b"shallowClone" if !second.is_empty() => (second, 2),
        _ => (first, 0),
    };
    match split_member(what) {
        None => {
            let names = [
                &b"Depends"[..],
                b"DependsUsingDeepClone",
                b"DependsUsingShallowClone",
            ];
            one(names[clone], vec![quoted(what)])
        }
        Some((class, b"class")) => {
            let names = [
                &b"DependsOnClass"[..],
                b"DependsOnClassUsingDeepClone",
                b"DependsOnClassUsingShallowClone",
            ];
            one(names[clone], vec![class_constant(class)?])
        }
        Some((class, method)) => {
            let names = [
                &b"DependsExternal"[..],
                b"DependsExternalUsingDeepClone",
                b"DependsExternalUsingShallowClone",
            ];
            one(names[clone], vec![class_constant(class)?, quoted(method)])
        }
    }
}

fn requires((what, value, more): Words) -> Option<Vec<Attribute>> {
    let name: &[u8] = match what {
        b"extension" => b"RequiresPhpExtension",
        b"function" => b"RequiresFunction",
        b"PHP" => b"RequiresPhp",
        b"PHPUnit" => b"RequiresPhpunit",
        b"OS" => b"RequiresOperatingSystem",
        b"OSFAMILY" => b"RequiresOperatingSystemFamily",
        b"setting" => b"RequiresSetting",
        _ => return None,
    };
    if value.is_empty() {
        return None;
    }
    if matches!(what, b"PHP" | b"PHPUnit") {
        let version = if more.is_empty() {
            at_least(value)
        } else {
            [value, b" ", more].concat()
        };
        return one(name, vec![quoted(&version)]);
    }
    let method = split_member(value).filter(|_| what == b"function");
    let (name, mut arguments) = match method {
        Some((class, method)) => (
            &b"RequiresMethod"[..],
            vec![class_constant(class)?, quoted(method)],
        ),
        None => (name, vec![quoted(&at_least(value))]),
    };
    if !more.is_empty() {
        arguments.push(quoted(&at_least(more)));
    }
    one(name, arguments)
}

/// "8.1" -> ">= 8.1"
fn at_least(version: &[u8]) -> Vec<u8> {
    let is_number = |c: &u8| matches!(c, b'.' | b'-') || c.is_ascii_digit();
    let len = version.iter().take_while(|c| is_number(c)).count();
    let suffix = &version[len..];
    let is_numbered = |name: &[u8]| {
        let number = suffix.strip_prefix(name);
        number.is_some_and(|n| matches!(n, [c] if *c == b'.' || c.is_ascii_digit()))
    };
    let is_version = len > 0
        && (matches!(suffix, b"" | b"dev")
            || [&b"RC"[..], b"alpha", b"beta"].into_iter().any(is_numbered));
    if is_version {
        return [&b">= "[..], version].concat();
    }
    version.to_vec()
}

fn uses(what: &[u8]) -> Option<Vec<Attribute>> {
    if let Some(function) = what.strip_prefix(b"::") {
        return one(b"UsesFunction", vec![quoted(function)]);
    }
    if what.contains(&b'_') {
        return None;
    }
    one(b"UsesClass", vec![class_constant(what)?])
}

/// An attribute for each line, which is an array in JSON.
fn test_with(text: &[u8]) -> Option<Vec<Attribute>> {
    const TAG: &[u8] = b"@testWith";
    let start = find(text, 0, TAG)? + TAG.len();
    let text = text[start..].trim_ascii();
    let mut rows = Vec::new();
    for line in text.split(|c| matches!(c, b'\n' | b'\r')) {
        let line = line.trim_ascii_start();
        let stars = line.iter().take_while(|&&c| c == b'*').count();
        let row = if rows.is_empty() {
            line
        } else {
            &line[stars..]
        }
        .trim_ascii();
        if row.is_empty() {
            continue;
        }
        if !row.starts_with(b"[") || !row.ends_with(b"]") {
            return None;
        }
        rows.push(Attribute {
            name: b"TestWithJson",
            arguments: vec![quoted(row)],
        });
    }
    Some(rows)
}

fn split_member(v: &[u8]) -> Option<(&[u8], &[u8])> {
    let at = v.windows(2).position(|part| part == b"::")?;
    Some((&v[..at], &v[at + 2..]))
}

/// "Name::class", when the name is valid.
fn class_constant(name: &[u8]) -> Option<Vec<u8>> {
    let is_part = |part: &[u8]| {
        part.first().is_some_and(|c| !c.is_ascii_digit())
            && part
                .iter()
                .all(|&c| c == b'_' || c >= 0x80 || c.is_ascii_alphanumeric())
    };
    let parts = name.strip_prefix(b"\\").unwrap_or(name);
    parts
        .split(|&c| c == b'\\')
        .all(is_part)
        .then(|| [name, b"::class"].concat())
}

/// The text as a string literal.
fn quoted(v: &[u8]) -> Vec<u8> {
    let mut out = vec![b'\''];
    for (i, &c) in v.iter().enumerate() {
        // a backslash before another character stands for itself
        if c == b'\'' || c == b'\\' && matches!(v.get(i + 1), None | Some(b'\'' | b'\\')) {
            out.push(b'\\');
        }
        out.push(c);
    }
    out.push(b'\'');
    out
}

/// The first two words after a tag and the rest of the line.
type Words<'a> = (&'a [u8], &'a [u8], &'a [u8]);

/// Finds what "@tag\s+(\S+)(?:\s+(\S+))?(?:\s+(.+\S))?\s*(?:\R|\*+/$)" does.
fn words<'a>(v: &'a [u8], tag: &[u8]) -> Option<Words<'a>> {
    let start = after_tag(v, tag)?;
    let word_len = |from: usize| v[from..].iter().take_while(|&&c| !is_space(c)).count();
    for first in (1..=word_len(start)).rev().map(|len| start + len) {
        let second = skip_space(v, first);
        if second > first {
            for end in (1..=word_len(second)).rev().map(|len| second + len) {
                if let Some(more) = last_word(v, end) {
                    return Some((&v[start..first], &v[second..end], more));
                }
            }
        }
        if let Some(more) = last_word(v, first) {
            return Some((&v[start..first], b"", more));
        }
    }
    None
}

/// What is left on the line from at on, when the annotation ends after it.
fn last_word(v: &[u8], at: usize) -> Option<&[u8]> {
    for start in (at + 1..=skip_space(v, at)).rev() {
        let len = v[start..].iter().take_while(|&&c| c != b'\n').count();
        for end in (start + 2..=start + len).rev() {
            if !is_space(v[end - 1]) && ends(v, end) {
                return Some(&v[start..end]);
            }
        }
    }
    ends(v, at).then_some(b"")
}

/// Only space comes before a line break or the end of the comment.
fn ends(v: &[u8], at: usize) -> bool {
    let end = skip_space(v, at);
    v[at..end].iter().any(|c| matches!(c, b'\n' | b'\r')) || closes(&v[end..])
}

/// One or more "*" and a "/" are left.
fn closes(v: &[u8]) -> bool {
    v.strip_suffix(b"/")
        .is_some_and(|stars| !stars.is_empty() && stars.iter().all(|&c| c == b'*'))
}

fn skip_space(v: &[u8], at: usize) -> usize {
    at + v[at..].iter().take_while(|&&c| is_space(c)).count()
}

/// Start of the text after the tag and space.
fn after_tag(v: &[u8], tag: &[u8]) -> Option<usize> {
    let tag = [&b"@"[..], tag].concat();
    let end = find(v, 0, &tag)? + tag.len();
    Some(skip_space(v, end)).filter(|&start| start > end)
}

/// The text after the tag up to the end of its line, which no space can follow.
fn rest_of_line<'a>(v: &'a [u8], tag: &[u8]) -> Option<&'a [u8]> {
    let start = after_tag(v, tag)?;
    let len = v[start..].iter().take_while(|&&c| c != b'\n').count();
    (start + 1..=start + len)
        .rev()
        .filter(|&end| !is_space(v[end - 1]))
        .find(|&end| matches!(v.get(end), Some(b'\n' | b'\r')) || closes(&v[skip_space(v, end)..]))
        .map(|end| &v[start..end])
}

/// Adds the attributes after the doc comment, with the space after it.
fn insert(s: &mut Stream, doc: usize, attributes: &[Attribute]) {
    let space = s.tokens()[doc + 1..]
        .first()
        .filter(|t| t.kind == Kind::Whitespace)
        .cloned();
    let mut tokens: Vec<Token> = Vec::new();
    for attribute in attributes {
        let mut code = [&b"<?php #[\\"[..], NAMESPACE, attribute.name].concat();
        if !attribute.arguments.is_empty() {
            code.extend([&b"("[..], &attribute.arguments.join(&b", "[..]), b")"].concat());
        }
        code.push(b']');
        tokens.extend(space.clone());
        let is_before = |t: &Token| t.kind != Kind::AttributeStart;
        tokens.extend(lex(&code).into_iter().skip_while(is_before));
    }
    s.insert_slice_at(doc + 1, tokens);
}

/// The line of a tag without its text, but with the ends of the doc comment.
fn without_text(line: &[u8]) -> Vec<u8> {
    let start = find(line, 0, b"/**");
    let end = line.windows(2).rposition(|part| part == b"*/");
    let line_break = line.iter().position(|&c| c == b'\n').unwrap_or(line.len());
    match (start, end) {
        (Some(start), None) => [&line[..start + 3], &line[line_break..]].concat(),
        (None, Some(end)) => [&line[..skip_space(line, 0)], &line[end..]].concat(),
        _ => Vec::new(),
    }
}

/// The attribute, or TestWith in place of TestWithJson, follows the doc comment.
fn has_attribute(s: &Stream, doc: usize, name: &[u8], imports: &[Import]) -> bool {
    let mut next = s.next_meaningful(doc);
    while let Some(start) = next.filter(|&i| s.kind(i) == Kind::AttributeStart) {
        let Some(end) = s.attribute_end(start) else {
            return false;
        };
        let mut is_name = true;
        let mut i = start + 1;
        while i < end {
            if is_name && (s.kind(i) == Kind::Ident || s.is_punct(Some(i), b"\\")) {
                let mut full = Vec::new();
                while s.kind(i) == Kind::Ident || s.is_punct(Some(i), b"\\") {
                    full.extend_from_slice(&s.at(i).value);
                    i += 1;
                }
                let full = resolve(&full, imports);
                let short = full.strip_prefix(NAMESPACE);
                if short.is_some_and(|short| {
                    short == name || name == b"TestWithJson" && short == b"TestWith"
                }) {
                    return true;
                }
                is_name = false;
                continue;
            }
            if s.is_any_punct(Some(i), &[b"(", b"["]) {
                i = s.match_forward(i).unwrap_or(end);
            } else if s.is_punct(Some(i), b",") {
                is_name = true;
            }
            i += 1;
        }
        next = s.next_meaningful(end);
    }
    false
}

/// The full name without a "\\" at the start.
fn resolve(name: &[u8], imports: &[Import]) -> Vec<u8> {
    if let Some(name) = name.strip_prefix(b"\\") {
        return name.to_vec();
    }
    let first = name.split(|&c| c == b'\\').next().unwrap_or(name);
    let full = imports.iter().find_map(|import| import.class_named(first));
    match full {
        Some(full) => {
            let full = full.strip_prefix(b"\\").unwrap_or(full);
            [full, &name[first.len()..]].concat()
        }
        None => name.to_vec(),
    }
}
