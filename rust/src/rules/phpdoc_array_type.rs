use crate::docblock::edit_docblocks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::type_expression::{map_types, parse_types, skip_hspace};

/// Writes phpdoc arrays as generics: "int[]" -> "array<int>".
pub struct PhpdocArrayType;

impl Fixer for PhpdocArrayType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocArrayTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocArrayTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_types(s, to_generic)
    }
}

const TAGS: &[&[u8]] = &[
    b"@extends",
    b"@implements",
    b"@method",
    b"@param",
    b"@param-out",
    b"@phpstan-import-type",
    b"@phpstan-var",
    b"@property",
    b"@property-read",
    b"@property-write",
    b"@psalm-import-type",
    b"@psalm-var",
    b"@return",
    b"@throws",
    b"@type",
    b"@var",
];

/// Calls map for each type, inner ones too, after a tag at the start of a line.
pub(super) fn edit_types(s: &mut Stream, map: fn(&[u8]) -> Option<Vec<u8>>) -> bool {
    edit_tag_types(s, |types| map_types(types, &mut |ty| map(ty)))
}

/// Calls rewrite for all that stands after such a tag.
pub(super) fn edit_tag_types(s: &mut Stream, rewrite: impl Fn(&[u8]) -> Option<Vec<u8>>) -> bool {
    edit_docblocks(s, |doc| {
        let mut changed = false;
        for line in &mut doc.lines {
            let Some((_, start)) = line
                .tag()
                .filter(|(tag, _)| TAGS.iter().any(|name| name.eq_ignore_ascii_case(tag)))
            else {
                continue;
            };
            let Some(types) = parse_types(&line.content, start) else {
                continue;
            };
            let old = &line.content[start..types.end];
            if let Some(new) = rewrite(old).filter(|new| new != old) {
                line.content.splice(start..types.end, new);
                changed = true;
            }
        }
        changed
    })
}

fn to_generic(ty: &[u8]) -> Option<Vec<u8>> {
    let (nullable, mut inner) = match ty.strip_prefix(b"?") {
        Some(inner) => (&b"?"[..], inner),
        None => (&b""[..], ty),
    };
    let first = inner.get(skip_hspace(inner, 0))?;
    if matches!(first, b'\'' | b'"') {
        return None;
    }
    let mut depth = 0;
    while let Some(rest) = without_brackets(inner) {
        inner = rest;
        depth += 1;
    }
    if depth == 0 {
        return None;
    }
    if inner.starts_with(b"(") && inner.ends_with(b")") {
        inner = &inner[1..inner.len() - 1];
    }
    Some(
        [
            nullable,
            &b"array<".repeat(depth),
            inner,
            &b">".repeat(depth),
        ]
        .concat(),
    )
}

/// "type" for "type []"
fn without_brackets(ty: &[u8]) -> Option<&[u8]> {
    let trim = |v: &[u8]| {
        v.iter()
            .rposition(|c| !matches!(c, b' ' | b'\t'))
            .map_or(0, |last| last + 1)
    };
    let open = ty.strip_suffix(b"]")?;
    let inner = open[..trim(open)].strip_suffix(b"[")?;
    Some(&inner[..trim(inner)]).filter(|inner| !inner.is_empty())
}
