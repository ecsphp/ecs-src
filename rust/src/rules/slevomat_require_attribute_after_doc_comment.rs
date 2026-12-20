use super::slevomat_long_type_hints::{expand_tabs, first_eol};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::statements::spaces_to_tabs;
use crate::stream::Stream;
use crate::token::Kind;

/// Moves a doc comment before the attributes that it follows.
pub struct RequireAttributeAfterDocComment;

impl Fixer for RequireAttributeAfterDocComment {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Attributes\RequireAttributeAfterDocCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Attributes/RequireAttributeAfterDocCommentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        while let Some(source) = with_moved_comment(s) {
            *s = Stream::from_source(&source);
            changed = true;
        }
        changed
    }
}

/// The source with the first such comment moved. Both stand on their own lines.
fn with_moved_comment(s: &Stream) -> Option<Vec<u8>> {
    let (first, doc) = (0..s.len()).find_map(|doc| {
        let mut first = (s.kind(doc) == Kind::DocComment).then_some(doc)?;
        while let Some(open) = s
            .prev_non_whitespace(first)
            .and_then(|end| s.attribute_start_of(end))
        {
            first = open;
        }
        let is_movable = first != doc && starts_line(s, first) && starts_line(s, doc);
        (is_movable && s.tokens().get(doc + 1)?.has_newline()).then_some((first, doc))
    })?;
    let source = s.render();
    let offset = |i: usize| s.tokens()[..i].iter().map(|t| t.value.len()).sum::<usize>();
    let line_start = |i: usize| {
        let before = source[..i].iter().rposition(|&c| c == b'\n');
        before.map_or(0, |at| at + 1)
    };
    let target = line_start(offset(first));
    let start = line_start(offset(doc));
    let end = offset(doc + 1);
    let end = end + source[end..].iter().position(|&c| c == b'\n')? + 1;
    let comment = spaces_to_tabs(&expand_tabs(&source[start..end], 0, first_eol(s)));
    Some(
        [
            &source[..target],
            &comment,
            &source[target..start],
            &source[end..],
        ]
        .concat(),
    )
}

fn starts_line(s: &Stream, i: usize) -> bool {
    i > 0 && s.kind(i - 1) == Kind::Whitespace && s.at(i - 1).has_newline()
}
