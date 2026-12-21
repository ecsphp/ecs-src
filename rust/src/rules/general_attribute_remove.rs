use std::collections::HashMap;

use crate::calls::is_namespace_operator;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes the attributes whose fully qualified name is configured in
/// "attributes". Without options it removes nothing.
#[derive(Clone, Default)]
pub struct GeneralAttributeRemove {
    attributes: Vec<Vec<u8>>,
}

impl Fixer for GeneralAttributeRemove {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\AttributeNotation\GeneralAttributeRemoveFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}AttributeNotation/GeneralAttributeRemoveFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// It does nothing without options, so it only runs with a config.
    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        if let Some(items) = options.get("attributes").and_then(Value::as_array) {
            configured.attributes = items
                .iter()
                .filter_map(Value::as_str)
                .map(|a| a.as_bytes().to_vec())
                .collect();
        }
        Some(Box::new(configured))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.attributes.is_empty() {
            return false;
        }
        let mut changed = false;
        let mut from = 0;
        while let Some(open) = (from..s.len()).find(|&j| s.kind(j) == Kind::AttributeStart) {
            let Some(group) = group(s, open) else {
                break;
            };
            let mut removed = 0;
            for a in &group.attributes {
                let name = fully_qualified_name(s, &a.name, a.name_start);
                if !self.attributes.contains(&name) {
                    continue;
                }
                clear_range(s, a.start, a.end);
                removed += 1;
                changed = true;
                if let Some(next) = non_empty_sibling(s, a.end, true)
                    && s.is_punct(Some(next), b",")
                {
                    clear(s, next);
                }
            }
            if removed > 0 && removed == group.attributes.len() {
                clear_range(s, group.start, group.end);
            }
            if removed > 0
                && let Some(last) = s.prev_meaningful(group.close)
                && s.is_punct(Some(last), b",")
            {
                clear(s, last);
            }
            from = group.end + 1;
        }
        changed
    }
}

/// An attribute: its tokens, the first token of its name and the name as
/// written.
struct Attribute {
    start: usize,
    end: usize,
    name_start: usize,
    name: Vec<u8>,
}

/// A "#[...]" with the space after it, and the comments before it when it
/// follows another one, like AttributeAnalyzer::collectOne.
struct Group {
    start: usize,
    end: usize,
    close: usize,
    attributes: Vec<Attribute>,
}

fn group(s: &Stream, open: usize) -> Option<Group> {
    let mut start = open;
    if let Some(prev) = s.prev_meaningful(open)
        && s.kind(prev) == Kind::AttributeEnd
        && let Some(next) = s.next_non_whitespace(prev)
    {
        start = next;
    }
    let close = s.attribute_end(open)?;
    let end = s.next_non_whitespace(close).map_or(close, |n| n - 1);
    Some(Group {
        start,
        end,
        close,
        attributes: attributes(s, open, close),
    })
}

/// AttributeAnalyzer::collectAttributes.
fn attributes(s: &Stream, open: usize, close: usize) -> Vec<Attribute> {
    let mut out: Vec<Attribute> = Vec::new();
    // None where PHP's index turns -1
    let mut index = Some(open);
    while let Some(at) = index {
        let start = at + 1;
        let name_start =
            (at + 1..s.len()).find(|&j| s.kind(j) == Kind::Ident || s.at(j).is(Kind::Punct, b"\\"));
        index = paren_comma_or_close(s, start);
        let Some(mut at) = index else {
            break;
        };
        let name = match (name_start, s.prev_meaningful(at)) {
            (Some(a), Some(b)) if b >= a => (a..=b).flat_map(|j| s.at(j).value.to_vec()).collect(),
            _ => Vec::new(),
        };
        if s.is_punct(Some(at), b"(") {
            let Some(end) = s.match_forward(at) else {
                break;
            };
            index = comma_or_close(s, end);
            let Some(next) = index else {
                break;
            };
            at = next;
        }
        out.push(Attribute {
            start,
            end: at - 1,
            name_start: name_start.unwrap_or(usize::MAX),
            name,
        });
        let next = if at < close {
            s.next_meaningful(at)
        } else {
            Some(at)
        };
        if next.is_none_or(|n| n >= close) {
            break;
        }
    }
    // the line break before "]" without a trailing comma is no part of the
    // last attribute
    let mut j = index.unwrap_or(0);
    while j > 0 {
        j -= 1;
        if s.kind(j) != Kind::Whitespace {
            break;
        }
        if s.at(j).value.iter().any(|&c| c == b'\r' || c == b'\n') {
            if let Some(last) = out.last_mut() {
                last.end = j.wrapping_sub(1);
            }
            break;
        }
    }
    out
}

fn paren_comma_or_close(s: &Stream, from: usize) -> Option<usize> {
    (from + 1..s.len())
        .find(|&j| s.kind(j) == Kind::AttributeEnd || s.is_any_punct(Some(j), &[b"(", b","]))
}

fn comma_or_close(s: &Stream, from: usize) -> Option<usize> {
    (from + 1..s.len()).find(|&j| s.kind(j) == Kind::AttributeEnd || s.is_punct(Some(j), b","))
}

fn clear(s: &mut Stream, i: usize) {
    s.set(i, Token::new(Kind::Whitespace, b""));
}

/// Tokens::clearRange.
fn clear_range(s: &mut Stream, a: usize, b: usize) {
    for j in a..=b.min(s.len().saturating_sub(1)) {
        clear(s, j);
    }
}

fn non_empty_sibling(s: &Stream, i: usize, forward: bool) -> Option<usize> {
    if forward {
        (i + 1..s.len()).find(|&j| !s.at(j).value.is_empty())
    } else {
        (0..i).rev().find(|&j| !s.at(j).value.is_empty())
    }
}

/// AttributeAnalyzer::determineAttributeFullyQualifiedName.
fn fully_qualified_name(s: &Stream, name: &[u8], name_start: usize) -> Vec<u8> {
    if name.starts_with(b"\\") {
        return name.to_vec();
    }
    let (namespace, scope_start, scope_end) = namespace_of(s, name_start);
    let uses = use_map(s, scope_start, scope_end);
    let (first, rest) = match name.iter().position(|&c| c == b'\\') {
        Some(i) => (&name[..i], &name[i..]),
        None => (name, &b""[..]),
    };
    if let Some(fqn) = uses.get(first) {
        return [fqn.as_slice(), rest].concat();
    }
    [namespace.as_slice(), b"\\", name].concat()
}

fn is_namespace_declaration(s: &Stream, i: usize) -> bool {
    s.is_keyword(Some(i), b"namespace") && !is_namespace_operator(s, i)
}

/// The name of the namespace around idx ("" for the global one) and the tokens
/// of its scope.
fn namespace_of(s: &Stream, idx: usize) -> (Vec<u8>, usize, usize) {
    let n = s.len();
    let last = n.saturating_sub(1);
    for i in 1..n {
        if !is_namespace_declaration(s, i) {
            continue;
        }
        let Some(decl_end) = (i + 1..n).find(|&j| s.is_any_punct(Some(j), &[b";", b"{"])) else {
            break;
        };
        let name: Vec<u8> = (i + 1..decl_end)
            .filter(|&j| s.kind(j) != Kind::Whitespace)
            .flat_map(|j| s.at(j).value.to_vec())
            .collect();
        let scope_end = if s.is_punct(Some(decl_end), b"{") {
            s.match_forward(decl_end).unwrap_or(last)
        } else {
            (decl_end + 1..n)
                .find(|&j| is_namespace_declaration(s, j))
                .map_or(last, |j| j - 1)
        };
        if idx >= decl_end && idx <= scope_end {
            return (name, decl_end, scope_end);
        }
    }
    (Vec::new(), 0, last)
}

/// The use imports in [lo, hi], by alias or last segment.
fn use_map(s: &Stream, lo: usize, hi: usize) -> HashMap<Vec<u8>, Vec<u8>> {
    let mut map = HashMap::new();
    for i in lo..=hi.min(s.len().saturating_sub(1)) {
        if !s.is_keyword(Some(i), b"use") {
            continue;
        }
        let Some(n) = s.next_meaningful(i) else {
            continue;
        };
        if s.is_any_keyword(Some(n), &[b"function", b"const"]) {
            continue;
        }
        let mut fqn = Vec::new();
        let mut alias = Vec::new();
        for j in n..s.len() {
            let t = s.at(j);
            if s.is_any_punct(Some(j), &[b";", b"{", b"("]) {
                break;
            }
            if matches!(t.kind, Kind::Keyword | Kind::Ident) && t.value.eq_ignore_ascii_case(b"as")
            {
                if let Some(a) = s.next_meaningful(j) {
                    alias = s.at(a).value.to_vec();
                }
                break;
            }
            if t.kind == Kind::Ident || t.is(Kind::Punct, b"\\") {
                fqn.extend_from_slice(&t.value);
            }
        }
        let fqn = fqn.strip_prefix(b"\\").unwrap_or(&fqn).to_vec();
        if fqn.is_empty() {
            continue;
        }
        if alias.is_empty() {
            alias = match fqn.iter().rposition(|&c| c == b'\\') {
                Some(k) => fqn[k + 1..].to_vec(),
                None => fqn.clone(),
            };
        }
        map.insert(alias, fqn);
    }
    map
}
