use crate::doc_lines::{annotations, split_lines};
use crate::doc_types::{TYPED_TAGS, tag_of, types_range};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;
use crate::type_expression::{
    callable_end, map_types_and_unions, members, name, parse_types, skip_hspace,
};

/// Writes nullable phpdoc types with "?": "null|Foo" -> "?Foo", or the other way
/// round with syntax "union".
#[derive(Clone, Copy, Default)]
pub struct PhpdocNullableType {
    /// syntax "union"
    pub union: bool,
}

impl Fixer for PhpdocNullableType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocNullableTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocNullableTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        match options.get("syntax").and_then(Value::as_str) {
            Some("question_mark") => f.union = false,
            Some("union") => f.union = true,
            _ => {}
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment {
                continue;
            }
            let mut lines = split_lines(&s.at(i).value);
            for annotation in annotations(&lines) {
                let lines = &mut lines[annotation.start..=annotation.end];
                let tag = tag_of(&lines[0]).to_vec();
                if !TYPED_TAGS.contains(&tag.as_slice()) {
                    continue;
                }
                self.normalize_annotation(lines, &tag);
                if tag == b"method" {
                    self.normalize_signature(&mut lines[0]);
                }
            }
            let v = lines.concat();
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

impl PhpdocNullableType {
    fn normalize(self, types: &[u8]) -> Option<Vec<u8>> {
        if !self.union {
            return map_types_and_unions(types, &to_question_mark);
        }
        let types = map_types_and_unions(types, &without_redundant_question_mark)?;
        map_types_and_unions(&types, &to_union)
    }

    /// Changes the type after the tag, which may span several lines.
    fn normalize_annotation(self, lines: &mut [Vec<u8>], tag: &[u8]) {
        let mut content = lines.concat();
        let Some((start, end)) = types_range(&content, tag) else {
            return;
        };
        let Some(types) = self.normalize(&content[start..end]) else {
            return;
        };
        content.splice(start..end, types);
        let new = split_lines(&content);
        if new.len() == lines.len() {
            lines.clone_from_slice(&new);
        }
    }

    /// Changes the types in the signature of "@method type name(type $a)".
    fn normalize_signature(self, line: &mut Vec<u8>) {
        const TAG: &[u8] = b"@method";
        let after_space = |i: usize| Some(skip_hspace(line, i)).filter(|&start| start > i);
        let signature = (0..line.len())
            .filter(|&star| line[star] == b'*')
            .map(|star| skip_hspace(line, star + 1))
            .filter(|&at| line[at..].starts_with(TAG))
            .find_map(|at| {
                let types = parse_types(line, after_space(at + TAG.len())?)?;
                let start = after_space(types.end)?;
                let end = callable_end(line, name(line, start)?)?;
                Some((start, end, self.normalize(&line[start..end])?))
            });
        if let Some((start, end, types)) = signature {
            line.splice(start..end, types);
        }
    }
}

fn is_null(ty: &[u8]) -> bool {
    ty.eq_ignore_ascii_case(b"null")
}

/// "null|Foo" -> "?Foo"
fn to_question_mark(ty: &[u8]) -> Vec<u8> {
    let (types, Some(b'|')) = members(ty) else {
        return ty.to_vec();
    };
    let other = match types[..] {
        [null, other] | [other, null] if is_null(null) && !is_null(other) => other,
        _ => return ty.to_vec(),
    };
    if other.starts_with(b"?") {
        other.to_vec()
    } else if members(other).1.is_some() {
        [b"?(", other, b")"].concat()
    } else {
        [b"?", other].concat()
    }
}

/// "null|?Foo" -> "null|Foo"
fn without_redundant_question_mark(ty: &[u8]) -> Vec<u8> {
    let (types, Some(b'|')) = members(ty) else {
        return ty.to_vec();
    };
    let has_question_mark = types.iter().any(|ty| ty.starts_with(b"?"));
    if !has_question_mark || !types.iter().any(|ty| is_null(ty)) {
        return ty.to_vec();
    }
    let types: Vec<&[u8]> = types
        .into_iter()
        .map(|ty| ty.strip_prefix(b"?").unwrap_or(ty))
        .collect();
    types.join(&b'|')
}

/// "?Foo" -> "null|Foo"
fn to_union(ty: &[u8]) -> Vec<u8> {
    match ty.strip_prefix(b"?") {
        Some(inner) if members(ty).1.is_none() => [b"null|", inner].concat(),
        _ => ty.to_vec(),
    }
}
