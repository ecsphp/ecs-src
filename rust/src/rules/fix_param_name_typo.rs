use crate::array_items::top_level;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{
    edit_tagged_comments, ends_word, find, skip, skip_space, variable_end,
};
use crate::text::is_space;
use crate::token::Kind;

/// Gives a @param with another name the name of the parameter.
pub struct FixParamNameTypo;

impl Fixer for FixParamNameTypo {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\FixParamNameTypoFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/FixParamNameTypoFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            let v = &s.at(i).value;
            let arguments = argument_names(s, i)?;
            let mut documented: Vec<Option<&[u8]>> = documented_names(v).map(Some).collect();
            let mut missing = Vec::new();
            for (k, argument) in arguments.iter().enumerate() {
                match documented.iter_mut().find(|name| **name == Some(argument)) {
                    Some(name) => *name = None,
                    None => missing.push((k, argument)),
                }
            }
            let mut seen = vec![false; arguments.len()];
            let mut out = v.to_vec();
            for (k, argument) in missing {
                if let Some(typo) = documented.get(k).copied().flatten() {
                    let known = arguments.iter().position(|name| name == typo);
                    out = rename(&out, typo, argument, known.map(|k| &mut seen[k]));
                }
            }
            Some(out)
        })
    }
}

/// The parameters of the first function after i.
fn argument_names(s: &Stream, i: usize) -> Option<Vec<Vec<u8>>> {
    let function = (i + 1..s.len()).find(|&j| s.is_any_keyword(Some(j), &[b"function", b"fn"]))?;
    let open = s.next_punct(function, &[b"("])?;
    let close = s.match_forward(open)?;
    let variables = top_level(s, open, close).filter(|&j| s.kind(j) == Kind::Variable);
    Some(variables.map(|j| s.at(j).value.to_vec()).collect())
}

/// The names in the "* @param" lines, without those of type callable.
fn documented_names(v: &[u8]) -> impl Iterator<Item = &[u8]> {
    v.split(|&c| c == b'\n').filter_map(|line| {
        let is_annotation = (0..line.len())
            .any(|i| line[i] == b'*' && line[skip(line, i + 1, is_space)..].starts_with(b"@param"));
        if !is_annotation {
            return None;
        }
        let mut from = 0;
        while let Some(tag) = find(line, from, b"@param") {
            from = tag + 1;
            let Some(start) = skip_space(line, tag + 6) else {
                continue;
            };
            // $this is a type, e.g. in Builder<$this>
            let name = (start..line.len())
                .filter_map(|i| Some(&line[i..variable_end(line, i)?]))
                .find(|name| *name != b"$this")?;
            return (!line[start..].starts_with(b"callable")).then_some(name);
        }
        None
    })
}

/// Renames the variable from in each @param line. One that is also the name of a
/// parameter stays the first time.
fn rename(v: &[u8], from: &[u8], to: &[u8], mut seen: Option<&mut bool>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut done = 0;
    let mut next = 0;
    while let Some(tag) = find(v, next, b"@param") {
        next = tag + 6;
        let line_end = skip(v, tag, |c| c != b'\n');
        let mut names = (next..line_end).filter(|&i| v[i..].starts_with(from));
        let Some(name) = names.find(|&i| ends_word(v, i + from.len())) else {
            continue;
        };
        next = name + from.len();
        if let Some(seen) = seen.as_mut().filter(|seen| !***seen) {
            **seen = true;
            continue;
        }
        out.extend_from_slice(&v[done..name]);
        out.extend_from_slice(to);
        done = next;
    }
    out.extend_from_slice(&v[done..]);
    out
}
