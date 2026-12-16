use crate::doc_lines::split_lines;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{drop_variable, edit_tagged_comments, find_tag, tagged_variable};

/// "@var int $a" -> "@var int" above a property.
pub struct RemoveSuperfluousVarName;

impl Fixer for RemoveSuperfluousVarName {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\RemoveSuperfluousVarNameFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/RemoveSuperfluousVarNameFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            const MODIFIERS: &[&[u8]] = &[b"public", b"protected", b"private", b"static"];
            if !s.is_any_keyword(s.next_meaningful(i), MODIFIERS) {
                return None;
            }
            let lines = split_lines(&s.at(i).value);
            let lines = lines.into_iter().map(|line| {
                let is_this = names_this(&line);
                let replacement = is_this.then_some(&b" self"[..]);
                drop_variable(&line, b"var", replacement).unwrap_or(line)
            });
            Some(lines.collect::<Vec<_>>().concat())
        })
    }
}

/// "@var $this"
fn names_this(line: &[u8]) -> bool {
    let mut from = 0;
    while let Some((start, tag_end)) = find_tag(line, from, &[b"var"]) {
        if let Some((_, start, end)) = tagged_variable(line, tag_end) {
            return &line[start..end] == b"$this";
        }
        from = start + 1;
    }
    false
}
