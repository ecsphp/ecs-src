use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::is_space;
use crate::token::Kind;

/// Starts the class names in PHPUnit annotations with a backslash: "@covers Foo" -> "@covers \\Foo".
pub struct PhpUnitFqcnAnnotation;

impl Fixer for PhpUnitFqcnAnnotation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitFqcnAnnotationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitFqcnAnnotationFixer.php")
    }

    fn priority(&self) -> i32 {
        -9
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"class") || !is_test_class(s, i) {
                continue;
            }
            let Some(open) = (i + 1..s.len()).find(|&j| s.is_punct(Some(j), b"{")) else {
                continue;
            };
            let Some(close) = s.match_forward(open) else {
                continue;
            };
            let doc = (0..open).rev().find(|&j| s.kind(j) == Kind::DocComment);
            for j in doc.unwrap_or(open)..close {
                if s.kind(j) != Kind::DocComment {
                    continue;
                }
                let v = s.at(j).value.split(|&c| c == b'\n').map(qualify);
                let v = v.collect::<Vec<_>>().join(&b'\n');
                if v != s.at(j).value {
                    s.set_value(j, v);
                    changed = true;
                }
            }
        }
        changed
    }
}

const TAGS: &[&[u8]] = &[
    b"expectedException",
    b"covers",
    b"coversDefaultClass",
    b"uses",
];

/// The class extends something and is, extends or implements a "...Test".
fn is_test_class(s: &Stream, class: usize) -> bool {
    let header: Vec<usize> = (class + 1..s.len())
        .take_while(|&j| !s.is_punct(Some(j), b"{"))
        .collect();
    if !header.iter().any(|&j| s.is_keyword(Some(j), b"extends")) {
        return false;
    }
    let names_test = |j: usize| {
        let v = s.at(j).value.as_slice();
        s.kind(j) == Kind::Ident
            && [
                &b"Test"[..],
                b"TestCase",
                b"TestInterface",
                b"TestCaseInterface",
            ]
            .iter()
            .any(|end| v.ends_with(end))
    };
    header.into_iter().any(names_test)
}

/// Adds the backslash to the class name in a docblock line.
fn qualify(line: &[u8]) -> Vec<u8> {
    let name = class_name(line).unwrap_or(line.len());
    let separator: &[u8] = if name < line.len() { b"\\" } else { b"" };
    [&line[..name], separator, &line[name..]].concat()
}

/// Where the unqualified class name of the line's annotation starts.
fn class_name(line: &[u8]) -> Option<usize> {
    let skip_space = |from: usize| from + line[from..].iter().take_while(|&&c| is_space(c)).count();
    let star = skip_space(0);
    if line.get(star) != Some(&b'*') {
        return None;
    }
    let at = skip_space(star + 1);
    let text = line[at..].strip_prefix(b"@")?;
    let tag_len = text.iter().take_while(|c| !is_space(**c)).count();
    if !TAGS.contains(&&text[..tag_len]) {
        return None;
    }
    let name = skip_space(at + 1 + tag_len);
    let v = &line[name..];
    let is_name = v
        .first()
        .is_some_and(|&c| c == b'_' || c.is_ascii_alphanumeric());
    (is_name && !v.starts_with(b"self::") && !v.starts_with(b"static::")).then_some(name)
}
