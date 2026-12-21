use crate::doc_lines::{Annotation, annotations, split_lines};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::text::{is_space, leading_space_len};
use crate::token::Kind;

/// Orders the annotations of a docblock by the tags of `order`: param, throws,
/// return by default.
#[derive(Clone)]
pub struct PhpdocOrder {
    order: Vec<String>,
}

impl Default for PhpdocOrder {
    fn default() -> Self {
        Self {
            order: ["param", "throws", "return"].map(String::from).to_vec(),
        }
    }
}

impl PhpdocOrder {
    /// Each tag followed by its phpstan- and psalm- variants, unless the variant
    /// is configured itself.
    fn configuration_order(&self) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        for tag in &self.order {
            out.push(tag.as_bytes().to_vec());
            for prefix in ["phpstan-", "psalm-"] {
                let variant = format!("{prefix}{tag}");
                if !self.order.contains(&variant) {
                    out.push(variant.into_bytes());
                }
            }
        }
        out
    }
}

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

    /// An `order` PHP rejects, with fewer than two tags or duplicates, keeps the
    /// default.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        if let Some(items) = options.get("order").and_then(Value::as_array) {
            let order: Vec<String> = items
                .iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect();
            let unique = order
                .iter()
                .enumerate()
                .all(|(k, tag)| !order[..k].contains(tag));
            if order.len() >= 2 && unique {
                configured.order = order;
            }
        }
        Some(Box::new(configured))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let order = self.configuration_order();
        let order: Vec<&[u8]> = order.iter().map(Vec::as_slice).collect();
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let v = order_doc(&s.at(i).value, &order);
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

fn order_doc(v: &[u8], order: &[&[u8]]) -> Vec<u8> {
    let mut v = v.to_vec();
    for k in 0..order.len() - 2 {
        v = move_after_last(v, order[k], &order[k + 1..]);
    }
    let last = order.len() - 1;
    move_before_first(v, order[last], &order[..last])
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
