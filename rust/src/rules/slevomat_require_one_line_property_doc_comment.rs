use super::slevomat_require_one_line_doc_comment::join_lines;
use crate::class_like::{MemberKind, members};
use crate::doc_comments::doc_before;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;

/// Puts the doc comment of a property on one line, when it has one tag and no description.
pub struct RequireOneLinePropertyDocComment;

impl Fixer for RequireOneLinePropertyDocComment {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\RequireOneLinePropertyDocCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/RequireOneLinePropertyDocCommentSniff.php")
    }

    fn priority(&self) -> i32 {
        -1
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut docs: Vec<usize> = members(s)
            .iter()
            .filter(|member| member.kind == MemberKind::Property)
            .filter_map(|member| doc_before(s, member.index))
            .collect();
        docs.dedup();
        let mut changed = false;
        for doc in docs {
            changed |= join_lines(s, doc);
        }
        changed
    }
}
