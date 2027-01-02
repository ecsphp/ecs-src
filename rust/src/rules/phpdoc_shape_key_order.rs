use std::cmp::Ordering;
use std::sync::LazyLock;

use crate::doc_types::{
    Preg, closing_bracket, edit_doc_comments, line_type_start, lines_of, quote_end,
    split_at_commas, tag_line, type_length,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Sorts the keys of phpdoc shapes: "array{b: int, a: int}" -> "array{a: int, b: int}".
#[derive(Clone, Copy, Default)]
pub struct PhpdocShapeKeyOrder {
    case_sensitive: bool,
}

impl Fixer for PhpdocShapeKeyOrder {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocShapeKeyOrderFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocShapeKeyOrderFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("case_sensitive").and_then(Value::as_bool) {
            f.case_sensitive = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_doc_comments(s, |doc| self.fix_doc(doc))
    }
}

/// An entry of a shape, with the space and "*" around it.
struct Item<'a> {
    leading: &'a [u8],
    entry: Vec<u8>,
    trailing: &'a [u8],
}

impl PhpdocShapeKeyOrder {
    fn fix_doc(&self, doc: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(doc.len());
        let mut done = 0;
        let mut next_line = 0;
        for line in lines_of(doc) {
            let line_start = next_line;
            next_line += line.len();
            if line_start < done {
                continue;
            }
            let Some(start) = type_start(line).map(|start| line_start + start) else {
                continue;
            };
            let Some(len) = type_length(&doc[start..]) else {
                continue;
            };
            out.extend_from_slice(&doc[done..start]);
            out.extend(self.sort_shapes(&doc[start..start + len]));
            done = start + len;
            if let Some((start, end)) = signature(line, doc, done) {
                out.extend_from_slice(&doc[done..start]);
                out.extend(self.sort_shapes(&doc[start..end]));
                done = end;
            }
        }
        out.extend_from_slice(&doc[done..]);
        out
    }

    fn sort_shapes(&self, ty: &[u8]) -> Vec<u8> {
        // "$" in PCRE also matches before the last "\n"
        static SHAPE: LazyLock<Preg> = LazyLock::new(|| {
            Preg::new(r"(?i)(?:^|[^\w\\-])((?:non-empty-)?(?:array|list)|object)\h*\n?$")
        });
        let mut out = Vec::with_capacity(ty.len());
        let mut i = 0;
        while let Some(&c) = ty.get(i) {
            let mut end = i + 1;
            if matches!(c, b'\'' | b'"') {
                end = quote_end(ty, i).map_or(ty.len(), |end| end + 1);
            } else if c == b'{'
                && let Some(shape) = SHAPE.captures(&ty[..i])
                && let Some(close) = closing_bracket(ty, i)
            {
                let mut items = self.items(&ty[i + 1..close]);
                if !shape[1].to_ascii_lowercase().ends_with(b"list") {
                    self.sort_items(&mut items);
                }
                for (n, item) in items.iter().enumerate() {
                    out.push(if n == 0 { b'{' } else { b',' });
                    out.extend_from_slice(item.leading);
                    out.extend_from_slice(&item.entry);
                    out.extend_from_slice(item.trailing);
                }
                // the "}" is left
                i = close;
                end = close + 1;
            }
            out.extend_from_slice(&ty[i..end]);
            i = end;
        }
        out
    }

    fn items<'a>(&self, content: &'a [u8]) -> Vec<Item<'a>> {
        let is_around = |c: &u8| matches!(c, b' ' | b'\t' | b'\r' | b'\n' | b'*');
        let parts = split_at_commas(content).into_iter();
        parts
            .map(|part| {
                let start = part.iter().take_while(|c| is_around(c)).count();
                let last = part.iter().rposition(|c| !is_around(c));
                let end = last.map_or(start, |last| last + 1);
                Item {
                    leading: &part[..start],
                    entry: self.sort_shapes(&part[start..end]),
                    trailing: &part[end..],
                }
            })
            .collect()
    }

    /// Sorts the entries but leaves what is around them, unless one has no key or
    /// an integer key. A last "..." stays last.
    fn sort_items(&self, items: &mut [Item]) {
        let mut count = items.len();
        if items.last().is_some_and(|item| item.entry.is_empty()) {
            count -= 1;
        }
        if items[..count]
            .last()
            .is_some_and(|item| item.entry.starts_with(b"..."))
        {
            count -= 1;
        }
        let entries = items[..count].iter();
        let Some(entries) = entries
            .map(|item| Some((key(&item.entry)?, item.entry.clone())))
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        // no sort_by: it may panic, as PHP's order of "10", "9" and "1a" is a cycle
        let mut sorted: Vec<(Vec<u8>, Vec<u8>)> = Vec::with_capacity(count);
        for entry in entries {
            let after = |other: &(Vec<u8>, _)| self.compare(&other.0, &entry.0).is_gt();
            let at = sorted.iter().rposition(|other| !after(other));
            sorted.insert(at.map_or(0, |at| at + 1), entry);
        }
        for (item, (_, entry)) in items.iter_mut().zip(sorted) {
            item.entry = entry;
        }
    }

    fn compare(&self, a: &[u8], b: &[u8]) -> Ordering {
        if self.case_sensitive {
            return a.cmp(b);
        }
        spaceship(&a.to_ascii_lowercase(), &b.to_ascii_lowercase()).then_with(|| spaceship(a, b))
    }
}

/// Where the type starts in the line of a tag that has one.
fn type_start(line: &[u8]) -> Option<usize> {
    static BOUND: LazyLock<Preg> =
        LazyLock::new(|| Preg::new(r"(?i)^[a-z_\x80-\xff][a-z0-9_\x80-\xff]*\h+(?:of|as)\h+"));
    let tag = tag_line(line)?;
    match tag.name.as_slice() {
        b"template" | b"template-covariant" | b"template-contravariant" => {
            let bound = BOUND.end(&line[tag.rest..]);
            (bound > 0).then_some(tag.rest + bound)
        }
        b"assert" | b"assert-if-false" | b"assert-if-true" | b"self-out" | b"this-out" => {
            tag.is_prefixed.then_some(tag.rest)
        }
        b"param-closure-this" => Some(tag.rest),
        _ => line_type_start(line),
    }
}

/// Start and end of "name(type $a)" after the return type of a "@method".
fn signature(line: &[u8], doc: &[u8], type_end: usize) -> Option<(usize, usize)> {
    static METHOD: LazyLock<Preg> =
        LazyLock::new(|| Preg::new(r"(?i)^\h*(?:/\*\*|\*)\h*@(?:phpstan-|psalm-)?method\h"));
    static SPACE: LazyLock<Preg> =
        LazyLock::new(|| Preg::new(r"(?i)^(\h+)[a-z_\x80-\xff][a-z0-9_\x80-\xff]*\("));
    if !METHOD.is_match(line) {
        return None;
    }
    let start = type_end + SPACE.captures(&doc[type_end..])?[1].len();
    Some((start, start + type_length(&doc[start..])?))
}

/// The key of "key: type", "key?: type" or "'key': type".
fn key(entry: &[u8]) -> Option<Vec<u8>> {
    static KEY: LazyLock<Preg> = LazyLock::new(|| {
        Preg::new(concat!(
            r#"(?i)^(?:'((?:[^'\\]|\\.)*)'|"((?:[^"\\]|\\.)*)""#,
            r"|([a-z_\x80-\xff][a-z0-9_\x80-\xff-]*))\h*\??\h*:",
        ))
    });
    let found = KEY.captures(entry)?;
    let is_constant = entry.get(found[0].len()) == Some(&b':');
    let key = (1..=3)
        .find_map(|n| found.get(n))
        .filter(|_| !is_constant)?;
    Some(key.as_bytes().to_vec())
}

/// PHP's "<=>" on two strings: numeric strings compare as numbers.
fn spaceship(a: &[u8], b: &[u8]) -> Ordering {
    let (Some(x), Some(y)) = (numeric(a), numeric(b)) else {
        return a.cmp(b);
    };
    if let (Ok(x), Ok(y)) = (x.parse::<i64>(), y.parse::<i64>()) {
        return x.cmp(&y);
    }
    let float = |text: &str| text.parse::<f64>().unwrap_or(0.0);
    float(x).partial_cmp(&float(y)).unwrap_or(Ordering::Equal)
}

/// The trimmed text of a PHP numeric string.
fn numeric(v: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(v).ok()?;
    let text = text.trim_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
    // Rust also parses "inf" and "nan"
    let is_part = |c: char| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-');
    (text.chars().all(is_part) && text.parse::<f64>().is_ok()).then_some(text)
}
