use crate::doc_lines::split_lines;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{edit_tagged_comments, find_tag, skip, variable_end};
use crate::text::is_space;

/// "@param int $userId User id" -> "@param int $userId"
pub struct RemoveParamDescriptionDuplicateName;

impl Fixer for RemoveParamDescriptionDuplicateName {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\RemoveParamDescriptionDuplicateNameFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/RemoveParamDescriptionDuplicateNameFixer.php")
    }

    fn priority(&self) -> i32 {
        7
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            let lines = split_lines(&s.at(i).value);
            let lines = lines
                .into_iter()
                .map(|line| without_description(&line).unwrap_or(line));
            Some(lines.collect::<Vec<_>>().concat())
        })
    }
}

fn without_description(line: &[u8]) -> Option<Vec<u8>> {
    let (name_start, name_end) = described_variable(line)?;
    let start = skip(line, name_end, is_blank);
    let end = description_end(line, start);
    let mut description = &line[start..end];
    while let [rest @ .., b'.' | b'!'] = description {
        description = rest;
    }
    let words: Vec<u8> = description
        .iter()
        .copied()
        .filter(|&c| !is_space(c))
        .collect();
    let name = &line[name_start + 1..name_end];
    words
        .eq_ignore_ascii_case(name)
        .then(|| [&line[..name_end], &line[end..]].concat())
}

fn is_blank(c: u8) -> bool {
    matches!(c, b' ' | b'\t')
}

/// The variable in "@param Type $name description".
fn described_variable(line: &[u8]) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some((start, tag_end)) = find_tag(line, from, &[b"param"]) {
        let variable = (tag_end + 3..line.len())
            .filter(|&i| is_space(line[tag_end]) && is_space(line[i - 1]))
            .filter_map(|i| Some((i, variable_end(line, i)?)))
            .find(|&(_, end)| {
                let next = skip(line, end, is_blank);
                next > end && line.get(next).is_some_and(|&c| !is_space(c))
            });
        if variable.is_some() {
            return variable;
        }
        from = start + 1;
    }
    None
}

/// Where the description ends, without the end of the comment and the line break.
fn description_end(line: &[u8], start: usize) -> usize {
    let trim = |end: usize, drop: fn(u8) -> bool| {
        line[start..end]
            .iter()
            .rposition(|&c| !drop(c))
            .map_or(start, |p| start + p + 1)
    };
    let end = trim(trim(line.len(), |c| matches!(c, b'\r' | b'\n')), is_blank);
    match line[start..end].ends_with(b"*/") {
        true => trim(end - 2, is_blank),
        false => end,
    }
}
