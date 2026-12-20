use crate::doc_lines::split_lines;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{edit_tagged_comments, ends_word, find, find_tag};

/// Removes "@var Type $this".
pub struct RemoveDeadVarThis;

impl Fixer for RemoveDeadVarThis {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\RemoveDeadVarThisFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/RemoveDeadVarThisFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            let mut lines = split_lines(&s.at(i).value);
            lines.retain(|line| !types_this(line));
            Some(lines.concat())
        })
    }
}

fn types_this(line: &[u8]) -> bool {
    let mut from = 0;
    while let Some((start, tag_end)) = find_tag(line, from, &[b"var"]) {
        let mut next = tag_end;
        while let Some(this) = find(line, next, b"$this") {
            if ends_word(line, tag_end) && ends_word(line, this + 5) {
                return true;
            }
            next = this + 1;
        }
        from = start + 1;
    }
    false
}
