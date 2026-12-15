use crate::doc_lines::split_lines;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;
use crate::type_expression::{parse_types, type_end};

/// Aligns types, names and descriptions of phpdoc tags in columns.
pub struct PhpdocAlign;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let v = align(&s.at(i).value);
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// Tags whose type is followed by a name.
const NAMED: &[&[u8]] = &[b"param", b"property"];
const UNNAMED: &[&[u8]] = &[b"return", b"throws", b"type", b"var"];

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

fn align(v: &[u8]) -> Vec<u8> {
    let mut lines = split_lines(v);
    let mut i = 0;
    while i < lines.len() {
        if !matches!(parse_line(&lines[i]), Some((_, Line::Tag(_)))) {
            i += 1;
            continue;
        }
        let len = lines[i..]
            .iter()
            .take_while(|line| parse_line(line).is_some())
            .count();
        if i + len == lines.len() {
            // the closing "*/" must come after the group
            break;
        }
        let aligned = align_group(&lines[i..i + len]);
        lines.splice(i..i + len, aligned);
        i += len + 1;
    }
    lines.concat()
}

fn align_group(lines: &[Vec<u8>]) -> Vec<Vec<u8>> {
    let lines: Vec<(&[u8], Line)> = lines.iter().filter_map(|line| parse_line(line)).collect();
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
                let mut width = name_width + type_width + 2;
                if last_tag.name == b"method" || NAMED.contains(&last_tag.name) {
                    width += subject_width + 1;
                }
                if has_static {
                    width += b"static ".len();
                }
                pad(&mut out, width + usize::from(!last_tag.ty.is_empty()));
                out.extend_from_slice(text);
            }
            Line::Tag(tag) => {
                last_tag = tag;
                out.extend([b" * @", tag.name].concat());
                pad(&mut out, name_width - tag.name.len() + 1);
                if has_static {
                    out.extend_from_slice(if tag.is_static {
                        b"static "
                    } else {
                        b"       "
                    });
                }
                out.extend_from_slice(tag.ty);
                if !tag.subject.is_empty() {
                    if type_width > 0 {
                        let chars = String::from_utf8_lossy(tag.ty).chars().count();
                        pad(&mut out, type_width - chars + 1);
                    }
                    out.extend_from_slice(tag.subject);
                    if !tag.description.is_empty() {
                        pad(&mut out, subject_width - tag.subject.len() + 1);
                    }
                } else if !tag.description.is_empty() {
                    pad(&mut out, type_width - tag.ty.len() + 1);
                }
                out.extend_from_slice(tag.description);
            }
        }
        out.push(b'\n');
        aligned.push(out);
    }
    aligned
}

fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | 0x0b | 0x0c)
}

fn skip_space(v: &[u8], i: usize) -> usize {
    i + v[i..].iter().take_while(|&&c| is_space(c)).count()
}

/// The indentation and what follows the "*". None for lines of other kinds.
fn parse_line(line: &[u8]) -> Option<(&[u8], Line<'_>)> {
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
    if is_tag && let Some(tag) = parse_tag(&text[1..]) {
        return Some((&line[..indent], Line::Tag(tag)));
    }
    let is_text =
        blanks > 0 && !text.is_empty() && !line.ends_with(b"*/") && !(is_tag && blanks == 1);
    is_text.then_some((&line[..indent], Line::Text(text)))
}

/// Parses a tag from its name on.
fn parse_tag(v: &[u8]) -> Option<Tag<'_>> {
    let end = v.iter().position(|&c| is_space(c)).unwrap_or(v.len());
    let name = &v[..end];
    let start = skip_space(v, end);
    if start == end {
        return None;
    }
    if NAMED.contains(&name) {
        return parse_named(name, v, start);
    }
    if name == b"method" && v.contains(&b'(') {
        return parse_method(name, v, start);
    }
    if name != b"method" && !UNNAMED.contains(&name) {
        return None;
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
    let close = v.iter().rposition(|&c| c == b')').filter(|&p| p >= start)?;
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
