use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Writes the docblocks of classes, functions and members on several lines.
pub struct PhpdocLineSpan;

impl Fixer for PhpdocLineSpan {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocLineSpanFixer.php")
    }

    fn priority(&self) -> i32 {
        5
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut depth = 0;
        let mut awaits_body = false;
        let mut function_depths = Vec::new();
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind == Kind::DocComment {
                if function_depths.is_empty()
                    && documents_element(s, i)
                    && let Some(v) = expanded(s, i)
                {
                    s.set_value(i, v);
                    changed = true;
                }
            } else if s.is_keyword(Some(i), b"function") {
                awaits_body = true;
            } else if s.is_punct(Some(i), b";") {
                awaits_body = false;
            } else if s.is_punct(Some(i), b"{") {
                depth += 1;
                if awaits_body {
                    function_depths.push(depth);
                    awaits_body = false;
                }
            } else if s.is_punct(Some(i), b"}") {
                if function_depths.last() == Some(&depth) {
                    function_depths.pop();
                }
                depth -= 1;
            }
        }
        changed
    }
}

/// A class, function, constant, enum case, method or property follows.
fn documents_element(s: &Stream, i: usize) -> bool {
    let mut has_modifier = false;
    let mut j = i;
    while j + 1 < s.len() {
        j += 1;
        let at = Some(j);
        match s.kind(j) {
            Kind::Whitespace | Kind::Comment | Kind::Ident => {}
            Kind::AttributeStart => match s.attribute_end(j) {
                Some(end) => j = end,
                None => return false,
            },
            Kind::Variable => return has_modifier,
            Kind::Punct if s.is_any_punct(at, &[b"?", b"|", b"&", b"\\"]) => {}
            Kind::Keyword => {
                if s.is_class_like(j)
                    || s.is_any_keyword(at, &[b"function", b"fn", b"const", b"case", b"var"])
                {
                    return true;
                }
                if s.is_keyword(at, b"use") {
                    return false;
                }
                has_modifier |=
                    s.is_property_modifier(j) || s.is_any_keyword(at, &[b"final", b"abstract"]);
            }
            _ => return false,
        }
    }
    false
}

fn expanded(s: &Stream, i: usize) -> Option<Vec<u8>> {
    let v = &s.at(i).value;
    if v.contains(&b'\n') {
        return None;
    }
    let text = v.strip_prefix(b"/**")?.strip_suffix(b"*/")?;
    let text = crate::text::trim_space(text);
    let space = match i {
        0 => b"",
        _ if s.kind(i - 1) == Kind::Whitespace => s.at(i - 1).value.as_slice(),
        _ => b"",
    };
    let indent = match space.iter().rposition(|&c| c == b'\n') {
        Some(br) => &space[br + 1..],
        None => b"",
    };
    let gap: &[u8] = if text.is_empty() { b"" } else { b" " };
    Some([b"/**\n", indent, b" *", gap, text, b"\n", indent, b" */"].concat())
}
