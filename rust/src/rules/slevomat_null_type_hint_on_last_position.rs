use super::slevomat_long_type_hints::rewrite_docs;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpdoc_parser::{DocType, TypeKind, unions};
use crate::stream::Stream;

/// "null|int" -> "int|null" in doc comments.
pub struct NullTypeHintOnLastPosition;

impl Fixer for NullTypeHintOnLastPosition {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\NullTypeHintOnLastPositionSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/NullTypeHintOnLastPositionSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let has_null = |doc: &[u8]| doc.windows(4).any(|v| v.eq_ignore_ascii_case(b"null"));
        rewrite_docs(s, has_null, move_null)
    }
}

/// Changes the first union with a null before another type.
fn move_null(doc: &[u8]) -> Option<Vec<u8>> {
    let is_null = |t: &DocType| t.kind == TypeKind::Name && t.text.eq_ignore_ascii_case(b"null");
    let (union, null) = unions(doc).into_iter().find_map(|union| {
        let null = union.members.iter().position(is_null)?;
        (null + 1 < union.members.len()).then_some((union, null))
    })?;
    let text = |t: &DocType| {
        let is_grouped = match t.kind {
            TypeKind::Union | TypeKind::Intersection | TypeKind::Nullable => true,
            _ => doc[t.range.start] == b'(',
        };
        match is_grouped {
            true => [b"(", &t.text[..], b")"].concat(),
            false => t.text.clone(),
        }
    };
    let mut types: Vec<Vec<u8>> = union.members.iter().map(text).collect();
    let null = types.remove(null);
    types.push(null);
    let (start, end) = (
        union.members[0].range.start,
        union.members[union.members.len() - 1].range.end,
    );
    let glue = &doc[union.members[0].range.end..union.members[1].range.start];
    let glue = match glue.trim_ascii() {
        b"|" => glue,
        _ => b"|",
    };
    Some([&doc[..start], &types.join(glue), &doc[end..]].concat())
}
