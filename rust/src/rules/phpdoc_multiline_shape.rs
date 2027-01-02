use std::sync::LazyLock;

use crate::doc_types::{
    Preg, closing_bracket, edit_doc_comments, is_trimmed, lines_of, quote_end, shape_name,
    split_at_commas, type_length, type_offset, without_tool_prefix,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

const TAGS_WITH_TYPES: &[&[u8]] = &[
    b"extends",
    b"implements",
    b"import-type",
    b"method",
    b"param",
    b"param-out",
    b"property",
    b"property-read",
    b"property-write",
    b"return",
    b"throws",
    b"type",
    b"var",
];

/// Puts each item of a phpdoc shape on its own line: "array{a: int, b: int}" is split
/// at its braces and commas.
#[derive(Clone)]
pub struct PhpdocMultilineShape {
    /// Lowercase tags, which win over include.
    exclude: Vec<String>,
    /// Lowercase tags, "@all" for all that have a type.
    include: Vec<String>,
    minimum_number_of_keys: i64,
    shapes: Vec<String>,
}

impl Default for PhpdocMultilineShape {
    fn default() -> Self {
        Self {
            exclude: Vec::new(),
            include: vec!["@all".into()],
            minimum_number_of_keys: 1,
            shapes: ["array", "list", "object"].map(String::from).to_vec(),
        }
    }
}

impl Fixer for PhpdocMultilineShape {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocMultilineShapeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocMultilineShapeFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let names = |key: &str| {
            let names = options.get(key)?.as_names()?;
            Some(names.iter().map(|name| name.to_ascii_lowercase()).collect())
        };
        let mut f = self.clone();
        if let Some(v) = names("exclude") {
            f.exclude = v;
        }
        if let Some(v) = names("include") {
            f.include = v;
        }
        if let Some(v) = names("shapes") {
            f.shapes = v;
        }
        let minimum = options.get("minimum_number_of_keys");
        if let Some(v) = minimum.and_then(Value::as_i64) {
            f.minimum_number_of_keys = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let indent = s.indent().as_bytes();
        edit_doc_comments(s, |doc| {
            let lines = lines_of(doc).into_iter();
            lines
                .flat_map(|line| self.fix_line(line, indent).unwrap_or_else(|| line.to_vec()))
                .collect()
        })
    }
}

impl PhpdocMultilineShape {
    fn fix_line(&self, line: &[u8], indent: &[u8]) -> Option<Vec<u8>> {
        static TAG: LazyLock<Preg> =
            LazyLock::new(|| Preg::new(r"(?i)^(\h*\*)\h*@([a-z][a-z-]*)\h+"));
        // "$" in PCRE also matches before the last "\n"
        static LINE_BREAK: LazyLock<Preg> = LazyLock::new(|| Preg::new(r"(\R)\n?$"));
        let found = TAG.captures(line)?;
        let tag = found[2].to_ascii_lowercase();
        if !matches_any(&tag, &self.include) || matches_any(&tag, &self.exclude) {
            return None;
        }
        let name = without_tool_prefix(&tag);
        let rest = found[0].len();
        let start = rest + type_offset(name, name.len() < tag.len(), &line[rest..]);
        let end = start + type_length(&line[start..])?;
        if line[end..].starts_with(b"*/") {
            return None;
        }
        let line_break = LINE_BREAK.captures(line);
        let line_break = line_break.as_ref().map_or(&b"\n"[..], |found| &found[1]);
        let new_line = [line_break, &found[1], b" "].concat();
        let split = self.split_shapes(&line[start..end], 0, indent, &new_line);
        Some([&line[..start], &split, &line[end..]].concat())
    }

    fn split_shapes(&self, ty: &[u8], level: usize, indent: &[u8], new_line: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(ty.len());
        let mut i = 0;
        while let Some(&c) = ty.get(i) {
            if matches!(c, b'\'' | b'"') {
                let end = quote_end(ty, i).map_or(ty.len(), |end| end + 1);
                out.extend_from_slice(&ty[i..end]);
                i = end;
                continue;
            }
            if c == b'{'
                && self.is_configured_shape(&ty[..i])
                && let Some(close) = closing_bracket(ty, i)
                && let Some(items) = self.items_to_split(&ty[i + 1..close])
            {
                let has_trailing_comma = trim(&ty[i + 1..close]).ends_with(b",");
                out.push(b'{');
                for (n, item) in items.iter().enumerate() {
                    out.extend_from_slice(new_line);
                    out.extend(indent.repeat(level + 1));
                    out.extend(self.split_shapes(item, level + 1, indent, new_line));
                    if n + 1 < items.len() || has_trailing_comma {
                        out.push(b',');
                    }
                }
                out.extend_from_slice(new_line);
                out.extend(indent.repeat(level));
                out.push(b'}');
                i = close + 1;
                continue;
            }
            out.push(c);
            i += 1;
        }
        out
    }

    fn is_configured_shape(&self, before: &[u8]) -> bool {
        shape_name(before)
            .is_some_and(|name| self.shapes.iter().any(|shape| shape.as_bytes() == name))
    }

    /// The items of a shape with enough keys.
    fn items_to_split<'a>(&self, content: &'a [u8]) -> Option<Vec<&'a [u8]>> {
        let mut items = split_at_commas(content);
        items = items.into_iter().map(trim).collect();
        items.retain(|item| !item.is_empty());
        let keys = items.iter().filter(|item| !item.starts_with(b"..."));
        let is_enough = i64::try_from(keys.count()).ok()? >= self.minimum_number_of_keys;
        (is_enough && !items.is_empty()).then_some(items)
    }
}

/// A name without "phpstan-" or "psalm-" also matches the tags with them.
fn matches_any(tag: &[u8], names: &[String]) -> bool {
    let unprefixed = without_tool_prefix(tag);
    names.iter().any(|name| {
        name.as_bytes() == tag
            || name.as_bytes() == unprefixed
            || (name == "@all" && TAGS_WITH_TYPES.contains(&unprefixed))
    })
}

fn trim(v: &[u8]) -> &[u8] {
    let start = v.iter().take_while(|&&c| is_trimmed(c)).count();
    let end = v
        .iter()
        .rposition(|&c| !is_trimmed(c))
        .map_or(start, |last| last + 1);
    &v[start..end]
}
