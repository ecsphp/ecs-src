use crate::doc_lines::split_lines;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{edit_tagged_comments, find_tag, skip, skip_space, variable_end};
use crate::text::is_space;

/// Removes a @param line with only a name.
pub struct RemoveDeadParam;

impl Fixer for RemoveDeadParam {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\RemoveDeadParamFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/RemoveDeadParamFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            let mut lines = split_lines(&s.at(i).value);
            lines.retain(|line| !is_dead(line));
            Some(lines.concat())
        })
    }
}

fn is_dead(line: &[u8]) -> bool {
    let mut from = 0;
    while let Some((start, tag_end)) = find_tag(line, from, &[b"param"]) {
        let name_end = skip_space(line, tag_end).and_then(|i| variable_end(line, i));
        if name_end.is_some_and(|end| skip(line, end, is_space) == line.len()) {
            return true;
        }
        from = start + 1;
    }
    false
}
