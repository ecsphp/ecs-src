use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes blank lines between imports of the same kind.
pub struct NoBlankLineBetweenImports;

impl Fixer for NoBlankLineBetweenImports {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Spacing\NoBlankLineBetweenImportsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Spacing/NoBlankLineBetweenImportsFixer.php")
    }

    fn priority(&self) -> i32 {
        -35
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let imports: Vec<usize> = (0..s.len())
            .filter(|&i| {
                s.is_keyword(Some(i), b"use")
                    && !s.is_punct(s.next_non_whitespace(i), b"(")
                    && !s.in_class_like_body(i)
            })
            .collect();
        let mut changed = false;
        for pair in imports.windows(2) {
            let (before, import) = (pair[0], pair[1]);
            let space = import - 1;
            let is_blank = s.kind(space) == Kind::Whitespace
                && s.at(space).value.iter().filter(|&&c| c == b'\n').count() > 1;
            if is_blank
                && s.is_punct(s.prev_meaningful(import), b";")
                && kind(s, before) == kind(s, import)
            {
                s.set_value(space, b"\n");
                changed = true;
            }
        }
        changed
    }
}

/// The function or const keyword after the use at i.
fn kind(s: &Stream, i: usize) -> Option<Vec<u8>> {
    let next = s
        .next_non_whitespace(i)
        .filter(|&next| s.is_any_keyword(Some(next), &[b"function", b"const"]))?;
    Some(s.at(next).value.to_ascii_lowercase())
}
