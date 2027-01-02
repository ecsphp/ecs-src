use crate::doc_lines::{annotations, split_lines};
use crate::doc_types::{tag_of, types_range};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::tagged_comments::find;
use crate::token::Kind;
use crate::type_expression::members;

/// Gives each thrown class its own tag: "@throws A|B" -> "@throws A" and
/// "@throws B", or joins them with format "union".
#[derive(Clone, Copy, Default)]
pub struct PhpdocMultilineThrows {
    /// format "union"
    pub union: bool,
}

impl Fixer for PhpdocMultilineThrows {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocMultilineThrowsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocMultilineThrowsFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        match options.get("format").and_then(Value::as_str) {
            Some("multi") => f.union = false,
            Some("union") => f.union = true,
            _ => {}
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let mut lines = split_lines(&s.at(i).value);
            let throws = bare_throws(&lines);
            if self.union {
                join(&mut lines, &throws);
            } else {
                split(&mut lines, &throws);
            }
            let v = lines.concat();
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// A "@throws" without a description.
struct Throws {
    start: usize,
    end: usize,
    types: Vec<u8>,
}

fn bare_throws(lines: &[Vec<u8>]) -> Vec<Throws> {
    let mut throws = Vec::new();
    for annotation in annotations(lines) {
        if tag_of(&lines[annotation.start]) != b"throws" {
            continue;
        }
        let content = lines[annotation.start..=annotation.end].concat();
        let Some((start, end)) = types_range(&content, b"throws") else {
            continue;
        };
        let types = &content[start..end];
        let mut rest = content.clone();
        for part in [b"*", &b"@throws"[..], types] {
            rest = replace_all(&rest, part, b"");
        }
        let is_trimmed = |c: &u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0 | 0x0b | 0x0c);
        if rest.iter().all(is_trimmed) {
            throws.push(Throws {
                start: annotation.start,
                end: annotation.end,
                types: types.to_vec(),
            });
        }
    }
    throws
}

fn join(lines: &mut [Vec<u8>], throws: &[Throws]) {
    let [first, others @ ..] = throws else {
        return;
    };
    if others.is_empty() {
        return;
    }
    let types: Vec<Vec<u8>> = throws
        .iter()
        .map(|throws| match members(&throws.types) {
            (_, Some(b'&')) => [b"(", throws.types.as_slice(), b")"].concat(),
            _ => throws.types.clone(),
        })
        .collect();
    let content = lines[first.start..=first.end].concat();
    lines[first.start] = replace_all(&content, &first.types, &types.join(&b'|'));
    for other in others {
        lines[other.start..=other.end].fill(Vec::new());
    }
}

fn split(lines: &mut [Vec<u8>], throws: &[Throws]) {
    for throws in throws {
        let (types, Some(b'|')) = members(&throws.types) else {
            continue;
        };
        let line = &mut lines[throws.start];
        let tag = replace_all(&replace_all(line, &throws.types, b""), b"\n", b"");
        *line = types
            .iter()
            .flat_map(|ty| [tag.as_slice(), ty, b"\n"].concat())
            .collect();
    }
}

fn replace_all(v: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut last = 0;
    while let Some(at) = find(v, last, from) {
        out.extend_from_slice(&v[last..at]);
        out.extend_from_slice(to);
        last = at + from.len();
    }
    out.extend_from_slice(&v[last..]);
    out
}
