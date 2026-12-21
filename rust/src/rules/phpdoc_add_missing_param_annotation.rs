use crate::calls::arguments;
use crate::doc_lines::{annotations, split_lines, tag_name};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Adds "@param mixed $a" for parameters without a type and annotation.
pub struct PhpdocAddMissingParamAnnotation;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment || !s.at(i).has_newline() {
                continue;
            }
            let parameters = untyped_parameters(s, i).unwrap_or_default();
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
    is_null_default: bool,
}

fn untyped_parameters(s: &Stream, doc: usize) -> Option<Vec<Parameter>> {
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
    let open = s.next_punct(function, &[b"("])?;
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
        is_null_default: default.eq_ignore_ascii_case(b"=null"),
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
            let start: &[u8] = if parameter.is_null_default {
                b"* @param null|mixed "
            } else {
                b"* @param mixed "
            };
            [&indent, start, &parameter.name, line_end].concat()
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
