use crate::calls::arguments;
use crate::doc_lines::split_lines;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{
    edit_tagged_comments, ends_word, find, is_word, skip, skip_space, variable_end,
};
use crate::text::is_space;
use crate::token::Kind;

/// "@param int" -> "@param int $a"
pub struct AddMissingParamName;

impl Fixer for AddMissingParamName {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\AddMissingParamNameFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/AddMissingParamNameFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            let v = &s.at(i).value;
            let missing = parameter_names(s, i)?
                .into_iter()
                .filter(|name| !has_name(v, name));
            let mut lines = split_lines(v);
            for name in missing {
                if let Some(line) = lines.iter_mut().find(|line| lacks_name(line)) {
                    *line = with_name(line, name);
                }
            }
            Some(lines.concat())
        })
    }
}

/// The parameters of the first function after i. Like PHP-CS-Fixer, this only
/// finds a lowercase "function".
fn parameter_names(s: &Stream, i: usize) -> Option<Vec<&[u8]>> {
    let function = (i + 1..s.len()).find(|&j| {
        s.kind(j) == Kind::Keyword
            && (s.at(j).value == b"fn" || (s.at(j).value == b"function" && !is_import(s, j)))
    })?;
    let open = s.next_punct(function, &[b"("])?;
    let close = s.match_forward(open)?;
    let mut names: Vec<&[u8]> = Vec::new();
    for (start, end) in arguments(s, open, close) {
        let mut j = start;
        while j <= end && s.kind(j) != Kind::Variable {
            j = s.attribute_end(j).unwrap_or(j) + 1;
        }
        if j <= end && !names.contains(&s.at(j).value.as_slice()) {
            names.push(&s.at(j).value);
        }
    }
    Some(names)
}

/// "use function a;" or "use A\{function b}"
fn is_import(s: &Stream, function: usize) -> bool {
    let name = s.next_meaningful(function);
    let after = name.and_then(|name| s.next_meaningful(name));
    s.is_keyword(s.prev_meaningful(function), b"use")
        || (name.is_some_and(|name| s.kind(name) == Kind::Ident) && !s.is_punct(after, b"("))
}

/// " $name" is in the comment.
fn has_name(v: &[u8], name: &[u8]) -> bool {
    let name = [b" ", name].concat();
    let mut from = 0;
    while let Some(at) = find(v, from, &name) {
        if ends_word(v, at + name.len()) {
            return true;
        }
        from = at + 1;
    }
    false
}

fn lacks_name(line: &[u8]) -> bool {
    let has_name = find(line, 0, b"@param")
        .is_some_and(|tag| (tag..line.len()).any(|i| variable_end(line, i).is_some()));
    !has_name && type_end(line).is_some()
}

/// End of the type in "@param Type description".
fn type_end(line: &[u8]) -> Option<(usize, usize)> {
    let mut from = 0;
    while let Some(tag) = find(line, from, b"@param ") {
        from = tag + 7;
        let end = skip(line, from, |c| {
            !matches!(c, b'$' | b'{' | b'<' | b' ' | b'\n')
        });
        let line_end = skip(line, end, |c| !matches!(c, b'$' | b'\n'));
        let is_last = line.get(line_end) == Some(&b'\n');
        if is_last && matches!(line[end], b' ' | b'\n') {
            return Some((tag, end));
        }
    }
    None
}

fn with_name(line: &[u8], name: &[u8]) -> Vec<u8> {
    if let Some(at) = name_without_dollar(line, &name[1..]) {
        return [&line[..at], b"$", &line[at..]].concat();
    }
    let end = type_end(line).map_or(line.len(), |(_, end)| end);
    [&line[..end], b" ", name, &line[end..]].concat()
}

/// Where the name is in "@param Type name".
fn name_without_dollar(line: &[u8], name: &[u8]) -> Option<usize> {
    let is_type = |c: u8| matches!(c, b'|' | b'[' | b']' | b'\\') || is_word(c);
    let mut from = 0;
    while let Some(tag) = find(line, from, b"@param") {
        from = tag + 6;
        let Some(start) = skip_space(line, from) else {
            continue;
        };
        let type_end = skip(line, start, is_type);
        let after_type = (type_end > start && line.get(type_end).is_some_and(|&c| is_space(c)))
            .then_some(type_end + 1);
        let starts = [after_type, Some(start)].into_iter().flatten();
        if let Some(at) = starts.into_iter().find(|&at| line[at..].starts_with(name)) {
            return Some(at);
        }
    }
    None
}
