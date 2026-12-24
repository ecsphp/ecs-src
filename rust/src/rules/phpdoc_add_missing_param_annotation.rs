use crate::calls::arguments;
use crate::doc_lines::{annotations, split_lines, tag_name};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Adds "@param mixed $a" for parameters without a type and annotation, and
/// unless only_untyped also "@param int $a" for the typed ones.
#[derive(Clone, Copy)]
pub struct PhpdocAddMissingParamAnnotation {
    pub only_untyped: bool,
}

impl Default for PhpdocAddMissingParamAnnotation {
    fn default() -> Self {
        PhpdocAddMissingParamAnnotation { only_untyped: true }
    }
}

impl Fixer for PhpdocAddMissingParamAnnotation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocAddMissingParamAnnotationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocAddMissingParamAnnotationFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(only_untyped) = options.get("only_untyped").and_then(Value::as_bool) {
            f.only_untyped = only_untyped;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment || !s.at(i).has_newline() {
                continue;
            }
            let parameters = if self.only_untyped {
                untyped_parameters(s, i)
            } else {
                all_parameters(s, i)
            };
            let parameters = parameters.unwrap_or_default();
            if parameters.is_empty() {
                continue;
            }
            if let Some(doc) = add_params(&s.at(i).value, &parameters) {
                s.set_value(i, doc);
                changed = true;
            }
        }
        changed
    }
}

struct Parameter {
    name: Vec<u8>,
    annotated_type: Vec<u8>,
}

fn annotated_type(native: &[u8], default: &[u8]) -> Vec<u8> {
    let native = if native.is_empty() { b"mixed" } else { native };
    if !native.starts_with(b"?") && default.eq_ignore_ascii_case(b"null") {
        return [b"null|", native].concat();
    }
    native.to_vec()
}

/// The parameters with their native types as text.
fn all_parameters(s: &Stream, doc: usize) -> Option<Vec<Parameter>> {
    let open = parameters_open(s, doc)?;
    let close = s.match_forward(open)?;
    let mut parameters = Vec::new();
    let (mut name, mut native, mut default) = (Vec::new(), Vec::new(), Vec::new());
    let (mut has_name, mut has_token) = (false, false);
    let mut depth = 0;
    let mut k = open + 1;
    while k <= close {
        let t = s.at(k);
        let is_end = k == close || depth == 0 && t.is(Kind::Punct, b",");
        if is_end {
            if has_token {
                parameters.push(Parameter {
                    name: std::mem::take(&mut name),
                    annotated_type: annotated_type(&native, &default),
                });
            }
            (native, default) = (Vec::new(), Vec::new());
            (has_name, has_token) = (false, false);
            k += 1;
            continue;
        }
        k += 1;
        if t.kind == Kind::AttributeStart {
            k = s.attribute_end(k - 1).map_or(k, |end| end + 1);
            continue;
        }
        if t.is_trivia() {
            continue;
        }
        has_token = true;
        if s.is_any_keyword(
            Some(k - 1),
            &[b"public", b"private", b"protected", b"readonly"],
        ) {
            continue;
        }
        if t.kind == Kind::Punct {
            match t.value.as_slice() {
                b"(" | b"[" | b"{" => depth += 1,
                b")" | b"]" | b"}" => depth -= 1,
                b"=" if depth == 0 => continue,
                _ => {}
            }
        }
        if t.kind == Kind::Variable {
            if depth == 0 {
                has_name = true;
                name = t.value.to_vec();
            } else if has_name {
                default.extend_from_slice(&t.value);
            }
        } else if has_name {
            default.extend_from_slice(&t.value);
        } else if t.is(Kind::Punct, b"...") {
            if native.is_empty() {
                native = b"array".to_vec();
            } else {
                native.extend_from_slice(b"[]");
            }
        } else if !t.is(Kind::Punct, b"&") {
            native.extend_from_slice(&t.value);
        }
    }
    Some(parameters)
}

/// The "(" of the function that the doc comment is for.
fn parameters_open(s: &Stream, doc: usize) -> Option<usize> {
    const MODIFIERS: &[&[u8]] = &[
        b"abstract",
        b"final",
        b"private",
        b"protected",
        b"public",
        b"static",
    ];
    let mut function = s.next_meaningful(doc)?;
    while s.is_any_keyword(Some(function), MODIFIERS) {
        function = s.next_meaningful(function)?;
    }
    if !s.is_keyword(Some(function), b"function") {
        return None;
    }
    s.next_punct(function, &[b"("])
}

fn untyped_parameters(s: &Stream, doc: usize) -> Option<Vec<Parameter>> {
    let open = parameters_open(s, doc)?;
    let list = arguments(s, open, s.match_forward(open)?);
    Some(
        list.iter()
            .filter_map(|&(start, end)| untyped_parameter(s, start, end))
            .collect(),
    )
}

fn untyped_parameter(s: &Stream, start: usize, end: usize) -> Option<Parameter> {
    const MODIFIERS: &[&[u8]] = &[b"public", b"private", b"protected", b"readonly"];
    let mut i = start;
    while s.kind(i) != Kind::Variable {
        let is_skipped = s.at(i).is_trivia()
            || s.is_punct(Some(i), b"&")
            || s.is_any_keyword(Some(i), MODIFIERS);
        if s.kind(i) == Kind::AttributeStart {
            i = s.attribute_end(i)?;
        } else if !is_skipped {
            return None;
        }
        i += 1;
        if i > end {
            return None;
        }
    }
    let default: Vec<u8> = s.tokens()[i + 1..=end]
        .iter()
        .filter(|t| !t.is_trivia())
        .flat_map(|t| t.value.to_vec())
        .collect();
    Some(Parameter {
        name: s.at(i).value.to_vec(),
        annotated_type: annotated_type(b"", default.strip_prefix(b"=").unwrap_or(&default)),
    })
}

fn add_params(doc: &[u8], parameters: &[Parameter]) -> Option<Vec<u8>> {
    let is_inherited = doc
        .windows(10)
        .any(|part| part.eq_ignore_ascii_case(b"inheritdoc"));
    if is_inherited {
        return None;
    }
    let mut lines = split_lines(doc);
    let mut documented = Vec::new();
    let mut place = lines.len() - 1;
    for annotation in annotations(&lines) {
        let text = &lines[annotation.start..=annotation.end];
        if tag_name(text) == b"param" {
            documented.extend(first_variable(&text.concat()));
            place = annotation.end + 1;
        }
    }
    let line_end: &[u8] = if doc.windows(2).any(|part| part == b"\r\n") {
        b"\r\n"
    } else {
        b"\n"
    };
    let last = lines.last()?;
    let is_blank = |c: &&u8| matches!(c, b' ' | b'\t');
    let indent = last.iter().take_while(is_blank).count();
    let indent = last[..indent].to_vec();
    let missing: Vec<Vec<u8>> = parameters
        .iter()
        .filter(|parameter| !documented.contains(&parameter.name))
        .map(|parameter| {
            [
                &indent,
                &b"* @param "[..],
                &parameter.annotated_type,
                b" ",
                &parameter.name,
                line_end,
            ]
            .concat()
        })
        .collect();
    if missing.is_empty() {
        return None;
    }
    lines.splice(place..place, missing);
    Some(lines.concat())
}

fn first_variable(v: &[u8]) -> Option<Vec<u8>> {
    let start = v.iter().position(|&c| c == b'$')?;
    let is_word = |c: &&u8| c.is_ascii_alphanumeric() || **c == b'_';
    let len = v[start + 1..].iter().take_while(is_word).count();
    (len > 0).then(|| v[start..=start + len].to_vec())
}
