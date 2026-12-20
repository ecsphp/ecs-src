use crate::doc_lines::{annotations, has_tag, has_text, split_lines};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::is_space;
use crate::token::Kind;

/// Separates annotations of different kinds with a blank line, and keeps others together.
pub struct PhpdocSeparation;

impl Fixer for PhpdocSeparation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocSeparationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocSeparationFixer.php")
    }

    fn priority(&self) -> i32 {
        -3
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let v = separate(&s.at(i).value);
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// Tags that stay together.
const GROUPS: &[&[&[u8]]] = &[
    &[b"author", b"copyright", b"license"],
    &[b"category", b"package", b"subpackage"],
    &[b"property", b"property-read", b"property-write"],
    &[b"deprecated", b"link", b"see", b"since"],
];

fn separate(v: &[u8]) -> Vec<u8> {
    let mut lines = split_lines(v);
    let description_end = (0..lines.len())
        .take_while(|&k| !has_tag(&lines[k]))
        .find(|&k| has_text(&lines[k]) && lines.get(k + 1).is_some_and(|next| has_tag(next)));
    if let Some(k) = description_end {
        add_blank(&mut lines[k]);
    }
    let all = annotations(&lines);
    let names: Vec<Vec<u8>> = all
        .iter()
        .map(|a| tag_name(&lines[a.start..=a.end].concat()))
        .collect();
    for k in 1..all.len() {
        let (end, next) = (all[k - 1].end, all[k].start);
        if belong_together(&names[k - 1], &names[k]) {
            lines[end + 1..next].iter_mut().for_each(Vec::clear);
        } else if end + 1 == next {
            add_blank(&mut lines[end]);
        } else {
            lines[end + 1..next - 1].iter_mut().for_each(Vec::clear);
        }
    }
    lines.concat()
}

fn belong_together(first: &[u8], second: &[u8]) -> bool {
    if first.is_empty() || second.is_empty() {
        return false;
    }
    first == second
        || GROUPS
            .iter()
            .any(|group| group.contains(&first) && group.contains(&second))
}

/// The first "@name" that a space, "(" or the end follows.
fn tag_name(v: &[u8]) -> Vec<u8> {
    v.split(|&c| c == b'@')
        .skip(1)
        .find_map(|v| {
            let len = v
                .iter()
                .take_while(|&&c| matches!(c, b'_' | b'-' | b'\\') || c.is_ascii_alphanumeric())
                .count();
            let is_end = v
                .get(len)
                .is_none_or(|&c| is_space(c) || matches!(c, b'(' | 0x0b));
            (len > 0 && is_end).then(|| v[..len].to_vec())
        })
        .unwrap_or_default()
}

/// Line::addBlank: adds a line with only the "*". A line that does not start with
/// "*" or has several line breaks stays.
fn add_blank(line: &mut Vec<u8>) {
    let star = line
        .iter()
        .take_while(|c| matches!(c, b' ' | b'\t'))
        .count();
    if line.get(star) != Some(&b'*') {
        return;
    }
    let Some(text_end) = line.iter().position(|c| matches!(c, b'\n' | b'\r')) else {
        return;
    };
    let breaks = &line[text_end..];
    let line_break: &[u8] = if breaks.starts_with(b"\r\n") {
        b"\r\n"
    } else {
        b"\n"
    };
    let is_simple = breaks
        .strip_prefix(line_break)
        .is_some_and(|rest| matches!(rest, b"" | b"\n" | b"\r\n"));
    if is_simple {
        let blank = [&line[..=star], line_break].concat();
        line.extend(blank);
    }
}
