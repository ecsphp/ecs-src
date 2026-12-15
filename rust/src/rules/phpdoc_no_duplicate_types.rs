use crate::docblock::edit_docblocks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::is_space;

/// Removes duplicates from a phpdoc union: "@param int|string|int" -> "@param int|string".
pub struct PhpdocNoDuplicateTypes;

impl Fixer for PhpdocNoDuplicateTypes {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocNoDuplicateTypesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocNoDuplicateTypesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_docblocks(s, |doc| {
            let mut changed = false;
            for line in &mut doc.lines {
                if let Some(content) = without_duplicates(&line.content) {
                    line.content = content;
                    changed = true;
                }
            }
            changed
        })
    }
}

const TAGS: &[&[u8]] = &[
    b"@param",
    b"@return",
    b"@var",
    b"@throws",
    b"@property",
    b"@property-read",
    b"@property-write",
    b"@method",
];

fn without_duplicates(line: &[u8]) -> Option<Vec<u8>> {
    let skip = |from: usize, space: bool| {
        from + line[from..]
            .iter()
            .take_while(|&&c| is_space(c) == space)
            .count()
    };
    let tag = line.iter().take_while(|&&c| c == b' ').count();
    let tag_end = skip(tag, false);
    if !TAGS
        .iter()
        .any(|name| name.eq_ignore_ascii_case(&line[tag..tag_end]))
    {
        return None;
    }
    let start = skip(tag_end, true);
    let end = skip(start, false);
    let ty = &line[start..end];
    // a "|" in a generic, shape or callable is not at the top level
    if ty.iter().any(|c| b"<>(){}[]".contains(c)) {
        return None;
    }
    let (nullable, union) = match ty.strip_prefix(b"?") {
        Some(union) => (&b"?"[..], union),
        None => (&b""[..], ty),
    };
    let mut kept: Vec<&[u8]> = Vec::new();
    let mut has_duplicate = false;
    for part in union.split(|&c| c == b'|') {
        if kept.iter().any(|other| other.eq_ignore_ascii_case(part)) {
            has_duplicate = true;
        } else {
            kept.push(part);
        }
    }
    has_duplicate.then(|| [&line[..start], nullable, &kept.join(&b'|'), &line[end..]].concat())
}
