use crate::doc_lines::{annotations, has_tag, has_text, split_lines};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::text::is_space;
use crate::token::Kind;

/// Separates annotations of different kinds with a blank line, and keeps those
/// of one of `groups` together. `skip_unlisted_annotations` leaves the spacing
/// alone where no group decides.
#[derive(Clone)]
pub struct PhpdocSeparation {
    groups: Vec<Vec<String>>,
    skip_unlisted: bool,
}

impl Default for PhpdocSeparation {
    fn default() -> Self {
        let groups = [
            ["author", "copyright", "license"],
            ["category", "package", "subpackage"],
            ["property", "property-read", "property-write"],
        ]
        .iter()
        .map(|group| group.map(String::from).to_vec())
        .chain([["deprecated", "link", "see", "since"]
            .map(String::from)
            .to_vec()])
        .collect();
        Self {
            groups,
            skip_unlisted: false,
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        if let Some(groups) = options.get("groups").and_then(groups_option) {
            configured.groups = groups;
        }
        if let Some(skip) = options
            .get("skip_unlisted_annotations")
            .and_then(Value::as_bool)
        {
            configured.skip_unlisted = skip;
        }
        Some(Box::new(configured))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let v = self.separate(&s.at(i).value);
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// A list of string lists; a PHP list with gaps comes as an object, read in
/// key order.
fn groups_option(v: &Value) -> Option<Vec<Vec<String>>> {
    php_list(v)?
        .into_iter()
        .map(|group| {
            let tags = php_list(group)?;
            Some(
                tags.into_iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect(),
            )
        })
        .collect()
}

fn php_list(v: &Value) -> Option<Vec<&Value>> {
    match v {
        Value::Array(items) => Some(items.iter().collect()),
        Value::Object(entries) => {
            let mut entries: Vec<_> = entries.iter().collect();
            entries.sort_by_key(|(key, _)| key.parse::<i64>().unwrap_or(0));
            Some(entries.into_iter().map(|(_, value)| value).collect())
        }
        _ => None,
    }
}

impl PhpdocSeparation {
    fn separate(&self, v: &[u8]) -> Vec<u8> {
        let mut lines = split_lines(v);
        if lines.len() < 2 {
            return v.to_vec();
        }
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
            match self.together(&names[k - 1], &names[k]) {
                Some(true) => lines[end + 1..next].iter_mut().for_each(Vec::clear),
                None if self.skip_unlisted => {}
                _ if end + 1 == next => add_blank(&mut lines[end]),
                _ => lines[end + 1..next - 1].iter_mut().for_each(Vec::clear),
            }
        }
        lines.concat()
    }

    /// PHP's shouldBeTogether: None when a tag is missing or no group lists either.
    fn together(&self, first: &[u8], second: &[u8]) -> Option<bool> {
        if first.is_empty() || second.is_empty() {
            return None;
        }
        if first == second {
            return Some(true);
        }
        for group in &self.groups {
            let first_in = in_group(first, group);
            let second_in = in_group(second, group);
            if first_in {
                return Some(second_in);
            }
            if second_in {
                return Some(false);
            }
        }
        None
    }
}

fn in_group(tag: &[u8], group: &[String]) -> bool {
    group.iter().any(|entry| {
        if entry.contains('*') {
            wildcard_match(entry.as_bytes(), tag)
        } else {
            entry.as_bytes() == tag
        }
    })
}

/// An entry with "*" for any characters, anchored at both ends.
fn wildcard_match(pattern: &[u8], tag: &[u8]) -> bool {
    let parts: Vec<&[u8]> = pattern.split(|&c| c == b'*').collect();
    let mut pos = 0;
    for (k, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if k == 0 {
            if !tag[pos..].starts_with(part) {
                return false;
            }
            pos += part.len();
            continue;
        }
        let Some(found) = tag[pos..].windows(part.len()).position(|w| w == *part) else {
            return false;
        };
        pos += found + part.len();
    }
    parts.last().is_none_or(|last| tag.ends_with(last))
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
