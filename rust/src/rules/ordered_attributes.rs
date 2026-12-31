use crate::fixer::{Fixer, SOURCE_BASE};
use crate::imports::resolve;
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Sorts attributes by name, in each "#[...]" and then the groups themselves.
/// With a custom order, those it lists come first.
#[derive(Clone, Default)]
pub struct OrderedAttributes {
    /// The full names in their order, None to sort by name.
    pub order: Option<Vec<Vec<u8>>>,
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
        let is_custom = options.get("sort_algorithm").and_then(Value::as_str) == Some("custom");
        let names = options.get("order").and_then(Value::as_names);
        let names = names.unwrap_or_default().into_iter();
        let names = names.map(|name| name.trim_start_matches('\\').as_bytes().to_vec());
        Some(Box::new(OrderedAttributes {
            order: is_custom.then(|| names.collect()),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.kind(i) != Kind::AttributeStart {
                i += 1;
                continue;
            }
            let Some((did_change, end)) = self.sort_run(s, i) else {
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
    key: Key,
}

/// An attribute in a group with the space and comments around it.
struct Attribute {
    start: usize,
    end: usize,
    key: Key,
}

/// The place in the custom order, then the name to sort by.
type Key = (usize, Vec<u8>);

impl OrderedAttributes {
    /// Attributes out of the custom order keep theirs behind it.
    fn key(&self, s: &Stream, at: usize, name: &[u8]) -> Key {
        let without_slash = |name: &[u8]| {
            let slashes = name.iter().take_while(|&&c| c == b'\\').count();
            name[slashes..].to_vec()
        };
        let Some(order) = &self.order else {
            return (0, without_slash(name));
        };
        let full = without_slash(&resolve(s, at, name));
        let place = order.iter().position(|listed| *listed == full);
        (place.unwrap_or(usize::MAX), Vec::new())
    }

    /// Sorts the groups that follow each other from open on. Returns whether that
    /// changed anything, and the last token of the groups.
    fn sort_run(&self, s: &mut Stream, open: usize) -> Option<(bool, usize)> {
        let mut changed = false;
        let mut groups = Vec::new();
        let mut next = open;
        let mut start = open;
        loop {
            let close = s.attribute_end(next)?;
            let mut attributes = attributes(s, next, close, &|at, name| self.key(s, at, name));
            let end = attributes.last()?.end;
            let is_sorted = attributes.is_sorted_by(|a, b| a.key <= b.key);
            attributes.sort_by(|a, b| a.key.cmp(&b.key));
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
                key: attributes.swap_remove(0).key,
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
}

fn attributes(
    s: &Stream,
    open: usize,
    close: usize,
    key: &dyn Fn(usize, &[u8]) -> Key,
) -> Vec<Attribute> {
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
        out.push(Attribute {
            start,
            end: end - 1,
            key: key(start, &name),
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
