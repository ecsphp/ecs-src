use std::sync::LazyLock;

use crate::doc_types::{
    Preg, edit_doc_comments, inner_line, is_trimmed, is_type_end, line_type_start, lines_of,
    opening_of, quote_end, shape_name,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::text::is_space;
use crate::token::Kind;

/// Adds a comma after the last item of a phpdoc shape on several lines: "b: int" before a
/// line with "}" -> "b: int,".
#[derive(Clone)]
pub struct PhpdocTrailingCommaInMultilineShape {
    shapes: Vec<String>,
}

impl Default for PhpdocTrailingCommaInMultilineShape {
    fn default() -> Self {
        Self {
            shapes: ["array", "list", "object"].map(String::from).to_vec(),
        }
    }
}

impl Fixer for PhpdocTrailingCommaInMultilineShape {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTrailingCommaInMultilineShapeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTrailingCommaInMultilineShapeFixer.php")
    }

    fn priority(&self) -> i32 {
        -1
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(shapes) = options.get("shapes").and_then(Value::as_names) {
            f.shapes = shapes.into_iter().map(String::from).collect();
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_doc_comments(s, |doc| self.fix_doc(doc))
    }
}

struct Bracket {
    kind: u8,
    is_configured_shape: bool,
    /// The last item so far starts with "...".
    is_variadic: bool,
    expects_item: bool,
}

impl PhpdocTrailingCommaInMultilineShape {
    fn fix_doc(&self, doc: &[u8]) -> Vec<u8> {
        let lines = lines_of(doc);
        let mut commas = vec![None; lines.len()];
        for (i, line) in lines.iter().enumerate() {
            let found = line_type_start(line).and_then(|start| self.commas(&lines, i, start));
            for (line, at) in found.unwrap_or_default() {
                commas[line] = Some(at);
            }
        }
        let mut out = Vec::with_capacity(doc.len() + lines.len());
        for (line, comma) in lines.iter().zip(commas) {
            let at = comma.unwrap_or(line.len());
            out.extend_from_slice(&line[..at]);
            if comma.is_some() {
                out.push(b',');
            }
            out.extend_from_slice(&line[at..]);
        }
        out
    }

    /// The lines, and where in them, that miss a comma in the type that starts in
    /// the line first. None when its brackets do not match or are not closed.
    fn commas(&self, lines: &[&[u8]], first: usize, start: usize) -> Option<Vec<(usize, usize)>> {
        static NO_CODE: LazyLock<Preg> = LazyLock::new(|| Preg::new(r"^\s*(?://|$)"));
        let mut brackets = Vec::new();
        self.scan(&lines[first][start..], &mut brackets)?;
        let mut commas = Vec::new();
        let mut last = first;
        let mut i = first;
        while let Some(bracket) = brackets.last() {
            i += 1;
            let content = inner_line(lines.get(i)?)?.content;
            if NO_CODE.is_match(content) {
                continue;
            }
            if content[0] == b'}'
                && bracket.kind == b'{'
                && bracket.is_configured_shape
                && !bracket.is_variadic
                && let Some(code) = code_len(lines[last])
                && !matches!(
                    lines[last][..code].last(),
                    Some(b',' | b'{' | b'(' | b'<' | b'|' | b'&' | b':')
                )
            {
                commas.push((last, code));
            }
            self.scan(content, &mut brackets)?;
            last = i;
        }
        Some(commas)
    }

    /// Opens and closes the brackets of a line, None when they do not match.
    fn scan(&self, v: &[u8], brackets: &mut Vec<Bracket>) -> Option<()> {
        let mut i = 0;
        while let Some(&c) = v.get(i) {
            if let Some(top) = brackets.last_mut() {
                if v[i..].starts_with(b"//") {
                    return Some(());
                }
                if top.expects_item && !is_space(c) && c != 0x0b && opening_of(c).is_none() {
                    top.expects_item = false;
                    top.is_variadic = v[i..].starts_with(b"...");
                }
            }
            match c {
                b'\'' | b'"' => i = quote_end(v, i).unwrap_or(v.len()),
                b'(' | b'<' | b'{' => brackets.push(Bracket {
                    kind: c,
                    is_configured_shape: c == b'{' && self.is_configured_shape(&v[..i]),
                    is_variadic: false,
                    expects_item: c == b'{',
                }),
                b')' | b'>' | b'}' => {
                    brackets
                        .pop()
                        .filter(|open| opening_of(c) == Some(open.kind))?;
                }
                _ => match brackets.last_mut() {
                    Some(top) if c == b',' && top.kind == b'{' => top.expects_item = true,
                    None if is_type_end(v, i) => return Some(()),
                    _ => {}
                },
            }
            i += 1;
        }
        Some(())
    }

    fn is_configured_shape(&self, before: &[u8]) -> bool {
        shape_name(before)
            .is_some_and(|name| self.shapes.iter().any(|shape| shape.as_bytes() == name))
    }
}

/// Length of the line without its "//" comment and the space before that. None
/// when a quote is not closed.
fn code_len(line: &[u8]) -> Option<usize> {
    let mut end = 0;
    while let Some(&c) = line.get(end) {
        match c {
            b'\'' | b'"' => end = quote_end(line, end)?,
            b'/' if line.get(end + 1) == Some(&b'/') => break,
            _ => {}
        }
        end += 1;
    }
    let last = line[..end].iter().rposition(|&c| !is_trimmed(c));
    Some(last.map_or(0, |last| last + 1))
}
