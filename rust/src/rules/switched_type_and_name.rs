use crate::doc_lines::split_lines;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{
    edit_tagged_comments, find_tag, is_word, skip, skip_space, variable_end,
};
use crate::text::is_space;

/// "@param $a int" -> "@param int $a"
pub struct SwitchedTypeAndName;

impl Fixer for SwitchedTypeAndName {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\SwitchedTypeAndNameFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/SwitchedTypeAndNameFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            let lines = split_lines(&s.at(i).value);
            let lines = lines
                .into_iter()
                .map(|line| switched(&line).unwrap_or(line));
            Some(lines.collect::<Vec<_>>().concat())
        })
    }
}

const TYPES: &[&str] = &[
    "string", "int", "integer", "float", "bool", "boolean", "array", "object", "callable",
    "iterable", "mixed", "void", "null", "false", "true", "self", "static", "parent", "resource",
    "scalar", "never", "number", "double",
];

fn switched(line: &[u8]) -> Option<Vec<u8>> {
    let mut from = 0;
    while let Some((start, tag_end)) = find_tag(line, from, &[b"param", b"var"]) {
        if let Some((name, name_end, type_start, type_end)) = name_and_type(line, tag_end) {
            return Some(
                [
                    &line[..name],
                    &line[type_start..type_end],
                    &line[name_end..type_start],
                    &line[name..name_end],
                    &line[type_end..],
                ]
                .concat(),
            );
        }
        from = start + 1;
    }
    None
}

/// Start and end of both in " $name Type".
fn name_and_type(line: &[u8], tag_end: usize) -> Option<(usize, usize, usize, usize)> {
    let name = skip_space(line, tag_end)?;
    let name_end = variable_end(line, name)?;
    let start = skip_space(line, name_end)?;
    let mut end = start;
    while let Some(&c) = line.get(end) {
        if is_word(c) || matches!(c, b'|' | b'\\' | b'[' | b']') {
            end += 1;
        } else if c == b'<' {
            let close = skip(line, end + 1, |c| !matches!(c, b'<' | b'>'));
            if line.get(close) != Some(&b'>') {
                break;
            }
            end = close + 1;
        } else {
            break;
        }
    }
    let found = &line[start..end];
    let is_known = found.iter().any(|c| br"\[]<>|".contains(c))
        || TYPES
            .iter()
            .any(|t| found.eq_ignore_ascii_case(t.as_bytes()));
    let has_text = |next: usize| line.get(next).is_some_and(|&c| !is_space(c));
    let ends_type =
        matches!(line.get(end), None | Some(b'\n')) || skip_space(line, end).is_some_and(has_text);
    (is_known && ends_type).then_some((name, name_end, start, end))
}
