use crate::doc_lines::{Annotation, annotations, split_lines, tag_name};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;
use crate::type_expression::parse_types;

/// Orders "@param" annotations like the parameters of the function.
pub struct PhpdocParamOrder;

impl Fixer for PhpdocParamOrder {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocParamOrderFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocParamOrderFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let mut rest = i + 1..s.len();
            if !rest.any(|j| s.is_any_keyword(Some(j), &[b"function", b"fn"])) {
                break;
            }
            let Some(open) = s.next_punct(i, &[b"("]) else {
                break;
            };
            let close = s.match_forward(open).unwrap_or(open);
            let names: Vec<&[u8]> = s.tokens()[open..close]
                .iter()
                .filter(|t| t.kind == Kind::Variable)
                .map(|t| t.value.as_slice())
                .collect();
            let v = order_params(&s.at(i).value, &names);
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

fn order_params(v: &[u8], names: &[&[u8]]) -> Vec<u8> {
    let mut lines = split_lines(v);
    let annotations = annotations(&lines);
    let is_param = |a: &Annotation| tag_name(&lines[a.start..=a.end]) == b"param";
    let Some(first) = annotations.iter().position(is_param) else {
        return v.to_vec();
    };
    let last = annotations.iter().rposition(is_param).unwrap_or(first);
    let annotations = &annotations[first..=last];
    let (params, others): (Vec<_>, Vec<_>) = annotations.iter().partition(|a| is_param(a));
    // text next to "/**" or "*/" stays where it is
    let first_line = annotations[0].start;
    let last_line = annotations.last().map_or(0, |a| a.end);
    if first_line == 0 || last_line + 1 == lines.len() {
        return v.to_vec();
    }
    let content = |a: &&Annotation| lines[a.start..=a.end].concat();
    let params: Vec<Vec<u8>> = params.iter().map(content).collect();

    let mut order: Vec<usize> = Vec::new();
    for name in names {
        for i in annotations_of(&params, name) {
            if !order.contains(&i) {
                order.push(i);
            }
        }
    }
    let unknown: Vec<usize> = (0..params.len()).filter(|i| !order.contains(i)).collect();
    order.extend(unknown);
    let sorted: Vec<Vec<u8>> = order
        .into_iter()
        .map(|i| params[i].clone())
        .chain(others.iter().map(content))
        .collect();
    for (annotation, content) in annotations.iter().zip(sorted) {
        for line in &mut lines[annotation.start..=annotation.end] {
            line.clear();
        }
        lines[annotation.start] = content;
    }
    lines.concat()
}

/// Indexes of the annotations of the parameter; several when one opens a "{".
fn annotations_of(params: &[Vec<u8>], name: &[u8]) -> Vec<usize> {
    let mut depth = 0;
    let mut block: Vec<usize> = Vec::new();
    for (i, content) in params.iter().enumerate() {
        let opens = content.contains(&b'{');
        if depth == 0 && documents(content, name) {
            if !opens {
                return vec![i];
            }
            block.push(i);
        } else if !block.is_empty() {
            block.push(i);
        }
        depth += i32::from(opens);
        depth -= content.iter().filter(|&&c| c == b'}').count() as i32;
        if !block.is_empty() && depth == 0 {
            return block;
        }
    }
    Vec::new()
}

/// The annotation is "@param [type] name".
fn documents(content: &[u8], name: &[u8]) -> bool {
    const TAG: &[u8] = b"@param";
    let blanks = |v: &[u8]| v.iter().take_while(|c| matches!(c, b' ' | b'\t')).count();
    let is_name = |v: &[u8]| {
        let v = v.strip_prefix(b"&").unwrap_or(v);
        v.strip_prefix(name).is_some_and(|rest| {
            !rest
                .first()
                .is_some_and(|&c| c == b'_' || c.is_ascii_alphanumeric())
        })
    };
    let mut tags = (0..content.len()).filter(|&at| content[at..].starts_with(TAG));
    tags.any(|at| {
        let before = content[..at].trim_ascii_end();
        let rest = &content[at + TAG.len()..];
        let rest = &rest[blanks(rest)..];
        before.ends_with(b"*")
            && (is_name(rest)
                || parse_types(rest, 0).is_some_and(|types| {
                    let after = &rest[types.end..];
                    is_name(&after[blanks(after)..])
                }))
    })
}
