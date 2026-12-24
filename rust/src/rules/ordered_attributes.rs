use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Sorts attributes by name, in each "#[...]" and then the groups themselves.
/// The custom order needs resolved names, so like blink it sorts nothing.
#[derive(Clone, Copy, Default)]
pub struct OrderedAttributes {
    pub custom: bool,
}

impl Fixer for OrderedAttributes {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\AttributeNotation\OrderedAttributesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}AttributeNotation/OrderedAttributesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let algorithm = options.get("sort_algorithm").and_then(Value::as_str);
        Some(Box::new(OrderedAttributes {
            custom: self.custom || algorithm == Some("custom"),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.custom {
            return false;
        }
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.kind(i) != Kind::AttributeStart {
                i += 1;
                continue;
            }
            let Some((did_change, end)) = sort_run(s, i) else {
                break;
            };
            changed |= did_change;
            i = end + 1;
        }
        changed
    }
}

/// A "#[...]" with the space after it, and the comments before it when it
/// follows another one.
struct Group {
    start: usize,
    end: usize,
    key: Vec<u8>,
}

/// An attribute in a group with the space and comments around it.
struct Attribute {
    start: usize,
    end: usize,
    name: Vec<u8>,
}

/// Sorts the groups that follow each other from open on. Returns whether that
/// changed anything, and the last token of the groups.
fn sort_run(s: &mut Stream, open: usize) -> Option<(bool, usize)> {
    let mut changed = false;
    let mut groups = Vec::new();
    let mut next = open;
    let mut start = open;
    loop {
        let close = s.attribute_end(next)?;
        let mut attributes = attributes(s, next, close);
        let end = attributes.last()?.end;
        let is_sorted = attributes.is_sorted_by(|a, b| a.name <= b.name);
        attributes.sort_by(|a, b| a.name.cmp(&b.name));
        if !is_sorted {
            let parts: Vec<&[Token]> = attributes
                .iter()
                .map(|a| &s.tokens()[a.start..=a.end])
                .collect();
            let tokens = parts.join(&Token::new(Kind::Punct, b","));
            changed |= s.replace_reordered(next + 1, end, tokens);
        }
        let after = s.next_non_whitespace(close);
        let end = after.map_or(close, |after| after - 1);
        groups.push(Group {
            start,
            end,
            key: attributes.swap_remove(0).name,
        });
        match s.next_meaningful(end) {
            Some(n) if s.kind(n) == Kind::AttributeStart => {
                start = end + 1;
                next = n;
            }
            _ => break,
        }
    }
    let end = groups.last()?.end;
    if !groups.is_sorted_by(|a, b| a.key <= b.key) {
        groups.sort_by(|a, b| a.key.cmp(&b.key));
        let tokens = groups
            .iter()
            .flat_map(|g| s.tokens()[g.start..=g.end].to_vec())
            .collect();
        changed |= s.replace_reordered(open, end, tokens);
    }
    Some((changed, end))
}

fn attributes(s: &Stream, open: usize, close: usize) -> Vec<Attribute> {
    let mut out = Vec::new();
    let mut start = open + 1;
    while s.next_meaningful(start - 1).is_some_and(|n| n < close) {
        let mut end = start;
        while end < close && !s.is_punct(Some(end), b",") {
            if s.is_any_punct(Some(end), &[b"(", b"[", b"{"]) {
                end = s.match_forward(end).unwrap_or(end);
            }
            end += 1;
        }
        let name: Vec<u8> = (start..end)
            .filter(|&j| !s.at(j).is_trivia())
            .take_while(|&j| !s.is_punct(Some(j), b"("))
            .flat_map(|j| s.at(j).value.to_vec())
            .collect();
        let backslashes = name.iter().take_while(|&&c| c == b'\\').count();
        out.push(Attribute {
            start,
            end: end - 1,
            name: name[backslashes..].to_vec(),
        });
        start = end + 1;
    }
    // the line break before "]" does not belong to the last attribute
    if let Some(last) = out.last_mut() {
        let space = (last.start..=last.end)
            .rev()
            .take_while(|&j| s.kind(j) == Kind::Whitespace)
            .find(|&j| s.at(j).has_newline());
        if let Some(j) = space.filter(|&j| j > last.start) {
            last.end = j - 1;
        }
    }
    out
}
