use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::{annotate_class, attribute_names, doc_comment_place};
use crate::stream::Stream;
use crate::token::Kind;

/// Marks classes, interfaces, traits and enums as "@no-named-arguments".
/// The description follows the tag; without fix_attribute attribute classes
/// are left alone, without fix_internal "@internal" ones.
#[derive(Clone)]
pub struct PhpdocTagNoNamedArguments {
    pub description: String,
    pub fix_attribute: bool,
    pub fix_internal: bool,
}

impl Default for PhpdocTagNoNamedArguments {
    fn default() -> Self {
        PhpdocTagNoNamedArguments {
            description: String::new(),
            fix_attribute: true,
            fix_internal: true,
        }
    }
}

impl Fixer for PhpdocTagNoNamedArguments {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTagNoNamedArgumentsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTagNoNamedArgumentsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(v) = options.get("description").and_then(Value::as_str) {
            f.description = v.to_owned();
        }
        if let Some(v) = options.get("fix_attribute").and_then(Value::as_bool) {
            f.fix_attribute = v;
        }
        if let Some(v) = options.get("fix_internal").and_then(Value::as_bool) {
            f.fix_internal = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let preventing: &[&[u8]] = if self.fix_internal {
            &[TAG]
        } else {
            &[b"internal", TAG]
        };
        let line = format!("@no-named-arguments {}", self.description);
        let line = line.trim_end_matches([' ', '\t', '\n', '\r', '\0', '\x0b']);
        let mut changed = false;
        for class in (1..s.len()).rev() {
            let is_anonymous = s.is_keyword(s.prev_meaningful(class), b"new");
            if !s.is_class_like(class) || is_anonymous {
                continue;
            }
            if !self.fix_attribute && is_attribute_class(s, class) {
                continue;
            }
            let before = s.len();
            changed |= annotate_class(s, class, TAG, preventing, &[]);
            let class = class + s.len() - before;
            if let Some(doc) =
                doc_comment_place(s, class).filter(|&i| s.kind(i) == Kind::DocComment)
                && let Some(v) = with_tag_line(&s.at(doc).value, line.as_bytes())
            {
                s.set_value(doc, v);
                changed = true;
            }
        }
        changed
    }
}

const TAG: &[u8] = b"no-named-arguments";

/// The class has the attribute "Attribute".
fn is_attribute_class(s: &Stream, class: usize) -> bool {
    let mut before = s.prev_meaningful(class);
    while let Some(p) = before.filter(|_| s.is_any_keyword(before, &[b"final", b"readonly"])) {
        before = s.prev_meaningful(p);
    }
    before
        .and_then(|end| Some((s.attribute_start_of(end)?, end)))
        .is_some_and(|(start, end)| {
            attribute_names(s, start, end)
                .iter()
                .any(|name| name.eq_ignore_ascii_case(b"attribute"))
        })
}

/// Replaces the tag and the text after it with tag_line.
fn with_tag_line(doc: &[u8], tag_line: &[u8]) -> Option<Vec<u8>> {
    let tag = [b"@", TAG].concat();
    let lines = doc.split_inclusive(|&c| c == b'\n').map(|line| {
        let start = line.windows(tag.len()).position(|part| part == tag);
        match start.filter(|_| line.ends_with(b"\n")) {
            Some(start) => [&line[..start], tag_line, b"\n"].concat(),
            None => line.to_vec(),
        }
    });
    Some(lines.collect::<Vec<_>>().concat()).filter(|v| v != doc)
}
