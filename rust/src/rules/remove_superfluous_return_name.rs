use crate::doc_lines::split_lines;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{
    drop_variable, edit_tagged_comments, ends_word, find_tag, skip, tagged_variable, variable_end,
};
use crate::text::is_space;

/// "@return int $a" -> "@return int"
pub struct RemoveSuperfluousReturnName;

impl Fixer for RemoveSuperfluousReturnName {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\RemoveSuperfluousReturnNameFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/RemoveSuperfluousReturnNameFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            let lines = split_lines(&s.at(i).value);
            let lines = lines.into_iter().map(|line| {
                let is_superfluous = has_superfluous_name(&line);
                let shorter = is_superfluous.then(|| drop_variable(&line, b"return", None));
                shorter.flatten().unwrap_or(line)
            });
            Some(lines.collect::<Vec<_>>().concat())
        })
    }
}

fn has_superfluous_name(line: &[u8]) -> bool {
    let variables = (0..line.len()).filter(|&i| variable_end(line, i).is_some());
    if variables.count() != 1 {
        return false;
    }
    let mut from = 0;
    let (tag_end, (type_end, start, end)) = loop {
        let Some((tag, tag_end)) = find_tag(line, from, &[b"return"]) else {
            return false;
        };
        if let Some(variable) = tagged_variable(line, tag_end) {
            break (tag_end, variable);
        }
        from = tag + 1;
    };
    // "@return $a is int ? int : string"
    let next = skip(line, end, is_space);
    let is_conditional = type_end == tag_end
        && (line.get(next) == Some(&b'?')
            || (line[next..].starts_with(b"is") && ends_word(line, next + 2)));
    &line[start..end] != b"$this" && !is_conditional
}
