use crate::doc_lines::{Annotation, annotations, split_lines};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::{is_space, leading_space_len};
use crate::token::Kind;

/// Orders the annotations of a docblock: param, throws, return.
pub struct PhpdocOrder;

impl Fixer for PhpdocOrder {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocOrderFixer.php")
    }

    fn priority(&self) -> i32 {
        -2
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let v = order(&s.at(i).value);
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

const ORDER: &[&[u8]] = &[
    b"param",
    b"phpstan-param",
    b"psalm-param",
    b"throws",
    b"phpstan-throws",
    b"psalm-throws",
    b"return",
    b"phpstan-return",
    b"psalm-return",
];

fn order(v: &[u8]) -> Vec<u8> {
    let mut v = v.to_vec();
    for k in 0..ORDER.len() - 2 {
        v = move_after_last(v, ORDER[k], &ORDER[k + 1..]);
    }
    let last = ORDER.len() - 1;
    move_before_first(v, ORDER[last], &ORDER[..last])
}

/// Moves the annotations with one of the tags behind the last one with tag.
fn move_after_last(v: Vec<u8>, tag: &[u8], tags: &[&[u8]]) -> Vec<u8> {
    let (mut lines, all) = parse(&v);
    let Some(end) = all
        .iter()
        .rfind(|a| has_tag(&lines, a, &[tag]))
        .map(|a| a.end)
    else {
        return v;
    };
    for a in all.iter().filter(|a| a.start < end) {
        if has_tag(&lines, a, tags) {
            let content = lines[a.start..=a.end].concat();
            lines[end].extend(content);
            remove(&mut lines, a);
        }
    }
    lines.concat()
}

/// Moves the annotations with one of the tags before the first one with tag.
fn move_before_first(v: Vec<u8>, tag: &[u8], tags: &[&[u8]]) -> Vec<u8> {
    let (mut lines, all) = parse(&v);
    let Some(start) = all
        .iter()
        .find(|a| has_tag(&lines, a, &[tag]))
        .map(|a| a.start)
    else {
        return v;
    };
    for a in all.iter().rev().filter(|a| a.end > start) {
        if has_tag(&lines, a, tags) {
            let mut content = lines[a.start..=a.end].concat();
            content.append(&mut lines[start]);
            lines[start] = content;
            remove(&mut lines, a);
        }
    }
    lines.concat()
}

fn parse(v: &[u8]) -> (Vec<Vec<u8>>, Vec<Annotation>) {
    let lines = split_lines(v);
    let all = annotations(&lines);
    (lines, all)
}

/// The first "@name" of the annotation that a space follows is one of the tags.
fn has_tag(lines: &[Vec<u8>], a: &Annotation, tags: &[&[u8]]) -> bool {
    lines[a.start]
        .split(|&c| c == b'@')
        .skip(1)
        .find_map(|v| {
            let len = v
                .iter()
                .take_while(|&&c| matches!(c, b'_' | b'-') || c.is_ascii_alphanumeric())
                .count();
            (len > 0 && (len == v.len() || leading_space_len(&v[len..]) > 0)).then(|| &v[..len])
        })
        .is_some_and(|name| tags.contains(&name))
}

/// Annotation::remove: blanks the lines, but keeps "/**" and "*/".
fn remove(lines: &mut [Vec<u8>], a: &Annotation) {
    for line in &mut lines[a.start..=a.end] {
        let start = line.windows(3).position(|part| part == b"/**");
        let end = line.windows(2).rposition(|part| part == b"*/");
        let text_end = line.iter().position(|&c| c == b'\n').unwrap_or(line.len());
        match (start, end) {
            (Some(start), None) => {
                line.drain(start + 3..text_end);
            }
            (None, Some(end)) => {
                let indent = line.iter().take_while(|&&c| is_space(c)).count();
                if indent < end {
                    line.drain(indent..end);
                }
            }
            _ => line.clear(),
        }
    }
}
