use crate::doc_lines::split_lines;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;
use crate::type_expression::{parse_types, type_end};

/// Aligns types, names and descriptions of phpdoc tags in columns. With
/// `"align": "left"` it puts `spacing` spaces between them instead.
#[derive(Clone)]
pub struct PhpdocAlign {
    left: bool,
    /// Spacing per tag, "_default" for the others; 1 when neither is set.
    spacing: Vec<(String, usize)>,
    tags: Vec<String>,
}

impl Default for PhpdocAlign {
    fn default() -> Self {
        Self {
            left: false,
            spacing: Vec::new(),
            tags: [
                "method", "param", "property", "return", "throws", "type", "var",
            ]
            .map(String::from)
            .to_vec(),
        }
    }
}

impl Fixer for PhpdocAlign {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocAlignFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocAlignFixer.php")
    }

    fn priority(&self) -> i32 {
        -42
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        if let Some(align) = options.get("align").and_then(Value::as_str) {
            configured.left = align == "left";
        }
        match options.get("spacing") {
            None | Some(Value::Null) => {}
            Some(Value::Object(entries)) => {
                configured.spacing = entries
                    .iter()
                    .map(|(tag, value)| (tag.clone(), spacing_value(value)))
                    .collect();
            }
            Some(value) => configured.spacing = vec![("_default".into(), spacing_value(value))],
        }
        match options.get("tags") {
            Some(Value::Array(items)) => {
                configured.tags = items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect();
            }
            // a PHP list with gaps, as array_diff gives, comes as an object
            Some(Value::Object(entries)) => {
                configured.tags = entries
                    .iter()
                    .filter_map(|(_, tag)| tag.as_str())
                    .map(String::from)
                    .collect();
            }
            _ => {}
        }
        Some(Box::new(configured))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let v = self.align(&s.at(i).value);
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// A number, truncated like PHP's int cast; 1 for a value PHP rejects.
fn spacing_value(v: &Value) -> usize {
    let n = match v {
        Value::Number(n) => n.parse::<f64>().map_or(1, |n| n as i64),
        _ => 1,
    };
    usize::try_from(n.max(1)).unwrap_or(1)
}

/// Tags whose type is followed by a name.
#[rustfmt::skip]
const NAMED: &[&[u8]] = &[
    b"param", b"property", b"property-read", b"property-write", b"phpstan-param",
    b"phpstan-property", b"phpstan-property-read", b"phpstan-property-write",
    b"phpstan-assert", b"phpstan-assert-if-true", b"phpstan-assert-if-false",
    b"psalm-param", b"psalm-param-out", b"psalm-property", b"psalm-property-read",
    b"psalm-property-write", b"psalm-assert", b"psalm-assert-if-true",
    b"psalm-assert-if-false",
];
const METHODS: &[&[u8]] = &[b"method", b"phpstan-method", b"psalm-method"];

#[derive(Default)]
struct Tag<'a> {
    name: &'a [u8],
    is_static: bool,
    ty: &'a [u8],
    /// Name of a param or property, or the signature of a method
    subject: &'a [u8],
    description: &'a [u8],
}

enum Line<'a> {
    Tag(Tag<'a>),
    /// The description of the tag before it goes on.
    Text(&'a [u8]),
}

impl PhpdocAlign {
    fn spacing_for(&self, tag: &[u8]) -> usize {
        let find = |name: &[u8]| {
            self.spacing
                .iter()
                .find(|(t, _)| t.as_bytes() == name)
                .map(|&(_, n)| n)
        };
        find(tag).or_else(|| find(b"_default")).unwrap_or(1)
    }

    /// The vertical width, or with left align the left one.
    fn indent(&self, vertical: isize, left: usize) -> usize {
        if self.left {
            left
        } else {
            usize::try_from(vertical).unwrap_or(0)
        }
    }

    fn align(&self, v: &[u8]) -> Vec<u8> {
        let mut lines = split_lines(v);
        let mut i = 0;
        while i < lines.len() {
            if !matches!(self.parse_line(&lines[i]), Some((_, Line::Tag(_)))) {
                i += 1;
                continue;
            }
            let len = lines[i..]
                .iter()
                .take_while(|line| self.parse_line(line).is_some())
                .count();
            if i + len == lines.len() {
                // the closing "*/" must come after the group
                break;
            }
            let aligned = self.align_group(&lines[i..i + len]);
            lines.splice(i..i + len, aligned);
            i += len + 1;
        }
        lines.concat()
    }

    fn align_group(&self, lines: &[Vec<u8>]) -> Vec<Vec<u8>> {
        let lines: Vec<(&[u8], Line)> = lines
            .iter()
            .filter_map(|line| self.parse_line(line))
            .collect();
        let tags = || {
            lines.iter().filter_map(|(_, line)| match line {
                Line::Tag(tag) => Some(tag),
                Line::Text(_) => None,
            })
        };
        let width = |part: for<'a> fn(&Tag<'a>) -> &'a [u8]| {
            tags().map(|tag| part(tag).len()).max().unwrap_or(0)
        };
        let name_width = width(|tag| tag.name);
        let type_width = width(|tag| tag.ty);
        let subject_width = width(|tag| tag.subject);
        let has_static = tags().any(|tag| tag.is_static);
        let pad = |out: &mut Vec<u8>, width: usize| out.resize(out.len() + width, b' ');
        let signed = |n: usize| n as isize;

        let mut last_tag = &Tag::default();
        let mut aligned = Vec::new();
        for (indent, line) in &lines {
            let mut out = indent.to_vec();
            match line {
                Line::Text(text) if text.starts_with(b"@") => {
                    out.extend([b" * ", *text].concat());
                }
                Line::Text(text) => {
                    out.extend_from_slice(b" * ");
                    let spacing = self.spacing_for(last_tag.name);
                    let mut extra = 2 * spacing;
                    if METHODS.contains(&last_tag.name) || NAMED.contains(&last_tag.name) {
                        extra += subject_width + spacing;
                    }
                    if has_static {
                        extra += b"static ".len();
                    }
                    if !last_tag.ty.is_empty() {
                        out.push(b' ');
                    }
                    let left = left_description_indent(last_tag, spacing);
                    pad(
                        &mut out,
                        self.indent(signed(name_width + type_width + extra), left),
                    );
                    out.extend_from_slice(text);
                }
                Line::Tag(tag) => {
                    last_tag = tag;
                    let spacing = self.spacing_for(tag.name);
                    out.extend([b" * @", tag.name].concat());
                    let mut type_indent = signed(name_width - tag.name.len() + spacing);
                    if has_static {
                        if tag.is_static {
                            pad(&mut out, self.indent(type_indent, spacing));
                            out.extend_from_slice(b"static");
                        } else {
                            pad(&mut out, self.indent(type_indent, 0));
                            pad(&mut out, self.indent(6, 0));
                        }
                        type_indent = signed(spacing);
                    }
                    let type_left = if tag.ty.is_empty() { 0 } else { spacing };
                    pad(&mut out, self.indent(type_indent, type_left));
                    out.extend_from_slice(tag.ty);
                    if !tag.subject.is_empty() {
                        let column = if type_width == 0 {
                            -1
                        } else {
                            signed(type_width)
                        };
                        let chars = String::from_utf8_lossy(tag.ty).chars().count();
                        pad(
                            &mut out,
                            self.indent(column - signed(chars) + signed(spacing), spacing),
                        );
                        out.extend_from_slice(tag.subject);
                        if !tag.description.is_empty() {
                            let gap = subject_width - tag.subject.len() + spacing;
                            pad(&mut out, self.indent(signed(gap), spacing));
                        }
                    } else if !tag.description.is_empty() {
                        let gap = type_width - tag.ty.len() + spacing;
                        pad(&mut out, self.indent(signed(gap), spacing));
                    }
                    out.extend_from_slice(tag.description);
                }
            }
            out.push(b'\n');
            aligned.push(out);
        }
        aligned
    }
}

/// The width of the tag line up to its description, with left align.
fn left_description_indent(tag: &Tag, spacing: usize) -> usize {
    let static_len = if tag.is_static { b"static".len() } else { 0 };
    [static_len, tag.name.len(), tag.ty.len(), tag.subject.len()]
        .into_iter()
        .filter(|&len| len > 0)
        .map(|len| len + spacing)
        .sum()
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | 0x0b | 0x0c)
}

fn skip_space(v: &[u8], i: usize) -> usize {
    i + v[i..].iter().take_while(|&&c| is_space(c)).count()
}

impl PhpdocAlign {
    /// The indentation and what follows the "*". None for lines of other kinds.
    fn parse_line<'a>(&self, line: &'a [u8]) -> Option<(&'a [u8], Line<'a>)> {
        let breaks = line.iter().rev().take_while(|c| matches!(c, b'\r' | b'\n'));
        let line = &line[..line.len() - breaks.count()];
        let mut indent = 0;
        loop {
            if line[indent..].starts_with(b"  ") {
                indent += 2;
            } else if line.get(indent) == Some(&b'\t') {
                indent += 1;
            } else {
                break;
            }
        }
        let star = indent + usize::from(line.get(indent) == Some(&b' '));
        if line.get(star) != Some(&b'*') {
            return None;
        }
        let is_blank = |c: &&u8| matches!(c, b' ' | b'\t');
        let blanks = line[star + 1..].iter().take_while(is_blank).count();
        let text = &line[star + 1 + blanks..];
        let is_tag = text.starts_with(b"@");
        if is_tag && let Some(tag) = self.parse_tag(&text[1..]) {
            return Some((&line[..indent], Line::Tag(tag)));
        }
        let is_text =
            blanks > 0 && !text.is_empty() && !line.ends_with(b"*/") && !(is_tag && blanks == 1);
        is_text.then_some((&line[..indent], Line::Text(text)))
    }

    /// Parses a tag from its name on.
    fn parse_tag<'a>(&self, v: &'a [u8]) -> Option<Tag<'a>> {
        let end = v.iter().position(|&c| is_space(c)).unwrap_or(v.len());
        let name = &v[..end];
        if name.is_empty() || !self.tags.iter().any(|tag| tag.as_bytes() == name) {
            return None;
        }
        let start = skip_space(v, end);
        if start == end {
            return None;
        }
        if NAMED.contains(&name) {
            return parse_named(name, v, start);
        }
        if METHODS.contains(&name) && v[end..].contains(&b'(') {
            return parse_method(name, v, start);
        }
        let ends_type = |at: usize| v.get(at).is_none_or(|&c| is_space(c));
        let ty = expression_end(v, start, &ends_type);
        if ty == start && start < v.len() && start - end < 2 {
            return None;
        }
        Some(Tag {
            name,
            ty: &v[start..ty],
            description: &v[skip_space(v, ty)..],
            ..Tag::default()
        })
    }
}

/// "@param type $name description"
fn parse_named<'a>(name: &'a [u8], v: &'a [u8], start: usize) -> Option<Tag<'a>> {
    let variable_at = |at: usize| {
        let at = skip_space(v, at);
        let rest = &v[at..];
        let rest = rest
            .strip_prefix(b"&")
            .or(rest.strip_prefix(b"..."))
            .unwrap_or(rest);
        matches!(rest, [b'$', c, ..] if !is_space(*c)).then_some(at)
    };
    let ty = expression_end(v, start, &|at| variable_at(at).is_some());
    let variable = variable_at(ty)?;
    let len = v[variable..].iter().take_while(|&&c| !is_space(c)).count();
    Some(Tag {
        name,
        ty: &v[start..ty],
        subject: &v[variable..variable + len],
        description: &v[skip_space(v, variable + len)..],
        ..Tag::default()
    })
}

/// "@method static type name(type $a) description"
fn parse_method<'a>(name: &'a [u8], v: &'a [u8], mut start: usize) -> Option<Tag<'a>> {
    let after = start + b"static".len();
    let is_static = v[start..].starts_with(b"static") && v.get(after).is_none_or(|&c| is_space(c));
    if is_static {
        start = skip_space(v, after);
    }
    let close = (start..v.len())
        .rev()
        .find(|&p| v[p] == b')' && v.get(p + 1).is_none_or(|&c| is_space(c)))?;
    let ty = spaced_type_end(v, start);
    let has_type = ty <= close;
    let signature = if has_type { skip_space(v, ty) } else { start };
    let mut tag = Tag {
        name,
        is_static,
        ty: if has_type { &v[start..ty] } else { b"" },
        subject: v.get(signature..=close).filter(|s| !s.is_empty())?,
        description: &v[skip_space(v, close + 1)..],
    };
    if tag.ty.is_empty() && is_static {
        tag.ty = b"static";
        tag.is_static = false;
    }
    Some(tag)
}

/// End of the type at start; start when there is none. When the text after the
/// type does not fit, PCRE tries shorter readings of the first type:
/// "mixed <b>TRUE</b>" ends after mixed.
fn expression_end(v: &[u8], start: usize, fits: &dyn Fn(usize) -> bool) -> usize {
    let Some(types) = parse_types(v, start) else {
        return start;
    };
    if fits(types.end) {
        return types.end;
    }
    (start + 1..types.first_end())
        .rev()
        .filter(|&end| is_space(v[end]) && fits(end))
        .find(|&end| type_end(&v[..end], start) == Some(end))
        .unwrap_or(start)
}

/// Ends at the first space outside brackets that no "|" or "&" follows.
fn spaced_type_end(v: &[u8], start: usize) -> usize {
    let mut depth: usize = 0;
    let mut end = start;
    let mut i = start;
    while let Some(c) = v.get(i) {
        match c {
            b'<' | b'[' | b'(' | b'{' => depth += 1,
            b'>' | b']' | b')' | b'}' => depth = depth.saturating_sub(1),
            b' ' | b'\t' => {
                if depth == 0 {
                    let blanks = v[i..].iter().take_while(|c| matches!(c, b' ' | b'\t'));
                    i += blanks.count();
                    if !matches!(v.get(i), Some(b'|' | b'&')) {
                        break;
                    }
                } else {
                    i += 1;
                }
                continue;
            }
            _ => {}
        }
        i += 1;
        end = i;
    }
    end
}
