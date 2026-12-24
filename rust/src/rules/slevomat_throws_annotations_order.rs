use std::cmp::Ordering;

use super::slevomat_long_type_hints::expand_tabs;
use crate::calls::relex;
use crate::doc_comments::{doc_before, text_end};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{line_end, spaces_to_tabs};
use crate::phpdoc_parser::{DocTag, TypeKind, tags};
use crate::sniff_properties;
use crate::stream::Stream;
use crate::with_options::with_options;

/// Sorts the "@throws" of a function by the name of the exception.
pub struct ThrowsAnnotationsOrder;

impl Fixer for ThrowsAnnotationsOrder {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\ThrowsAnnotationsOrderSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/ThrowsAnnotationsOrderSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// "caseSensitive": upper case names go first.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let case_sensitive = sniff_properties::bool(options, "caseSensitive", false);
        with_options(
            ThrowsAnnotationsOrder,
            case_sensitive,
            |&case_sensitive, s| fix_with(case_sensitive, s),
        )
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(false, s)
    }
}

fn fix_with(case_sensitive: bool, s: &mut Stream) -> bool {
    let mut docs: Vec<usize> = (0..s.len())
        .filter(|&i| s.is_keyword(Some(i), b"function"))
        .filter_map(|i| doc_before(s, i))
        .collect();
    docs.dedup();
    let mut changed = false;
    for doc in docs {
        if let Some(sorted) = sort(&s.at(doc).value, line_end(s), case_sensitive) {
            s.set_value(doc, sorted);
            changed = true;
        }
    }
    if changed {
        relex(s);
    }
    changed
}

fn sort(doc: &[u8], eol: &[u8], case_sensitive: bool) -> Option<Vec<u8>> {
    if !doc.windows(7).any(|part| part == b"@throws") {
        return None;
    }
    let mut throws = tags(doc)?;
    throws.retain(|tag| doc[tag.name.clone()] == *b"@throws");
    for tag in &mut throws {
        tag.end = text_end(doc, tag);
    }
    let names: Vec<&[u8]> = throws.iter().map(exception).collect();
    let mut order: Vec<usize> = (0..names.len()).collect();
    order.sort_by(|&a, &b| compare(names[a], names[b], case_sensitive));
    if order.is_sorted() {
        return None;
    }
    let (first, last) = (throws.first()?, throws.last()?);
    let line = doc[..first.name.start].iter().rposition(|&c| c == b'\n');
    let is_blank = |v: &[u8]| v.iter().all(|c| c.is_ascii_whitespace() || *c == b'*');
    let is_block = throws
        .windows(2)
        .all(|pair| is_blank(&doc[pair[0].end..pair[1].name.start]));
    let Some(line) = line.filter(|_| is_block) else {
        return Some(swap(doc, &throws, &order));
    };
    let expanded = |start: usize, end: usize| {
        let before = expand_tabs(&doc[..start], 0, eol).len();
        expand_tabs(&doc[..end], 0, eol).split_off(before)
    };
    let indent = [eol, &expanded(line + 1, first.name.start)].concat();
    let contents: Vec<Vec<u8>> = order
        .iter()
        .map(|&at| expanded(throws[at].name.start, throws[at].end))
        .collect();
    let rest = &doc[last.end..];
    let blanks = match last.name.end == last.end {
        true => 0,
        false => rest
            .iter()
            .take_while(|c| matches!(c, b' ' | b'\t'))
            .count(),
    };
    let sorted = spaces_to_tabs(&contents.join(indent.as_slice()));
    Some([&doc[..first.name.start], &sorted, &rest[blanks..]].concat())
}

/// Keeps what is between the tags where it is.
fn swap(doc: &[u8], throws: &[DocTag], order: &[usize]) -> Vec<u8> {
    let mut out = Vec::with_capacity(doc.len());
    let mut end = 0;
    for (old, &new) in throws.iter().zip(order) {
        out.extend_from_slice(&doc[end..old.name.start]);
        out.extend_from_slice(&doc[throws[new].name.start..throws[new].end]);
        end = old.end;
    }
    out.extend_from_slice(&doc[end..]);
    out
}

fn exception(tag: &DocTag) -> &[u8] {
    let Some(t) = &tag.doc_type else {
        return b"";
    };
    match t.members.first() {
        Some(first) if t.kind == TypeKind::Union && first.kind == TypeKind::Name => &first.text,
        _ => &t.text,
    }
}

fn compare(a: &[u8], b: &[u8], case_sensitive: bool) -> Ordering {
    let parts = |name: &[u8]| -> Vec<Vec<u8>> {
        let start = name.iter().take_while(|&&c| c == b'\\').count();
        let parts = name[start..].split(|&c| c == b'\\');
        match case_sensitive {
            true => parts.map(<[u8]>::to_vec).collect(),
            false => parts.map(<[u8]>::to_ascii_lowercase).collect(),
        }
    };
    parts(a).cmp(&parts(b))
}
