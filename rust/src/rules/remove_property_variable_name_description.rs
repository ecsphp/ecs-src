use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::find_tag;
use crate::text::is_space;
use crate::token::{Kind, Token};

/// "@var int $a" -> "@var int" above $a.
pub struct RemovePropertyVariableNameDescription;

impl Fixer for RemovePropertyVariableNameDescription {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Annotation\RemovePropertyVariableNameDescriptionFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Annotation/RemovePropertyVariableNameDescriptionFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.at(i).is_comment()
                && let Some(v) = without_name(s, i)
            {
                let is_line = s.at(i).is_line_comment();
                let kind = if is_line {
                    Kind::Comment
                } else {
                    Kind::DocComment
                };
                s.set(i, Token::new(kind, v));
                changed = true;
            }
        }
        changed
    }
}

fn without_name(s: &Stream, i: usize) -> Option<Vec<u8>> {
    let v = &s.at(i).value;
    let (_, tag_end) = find_tag(v, 0, &[b"var"])?;
    if find_tag(v, tag_end, &[b"var"]).is_some() {
        return None;
    }
    let variable = (i + 1..s.len()).find(|&j| s.kind(j) == Kind::Variable)?;
    let name = [b" ", s.at(variable).value.as_slice()].concat();
    let mut lines: Vec<&[u8]> = v.split(|&c| c == b'\n').collect();
    let line = lines
        .iter_mut()
        .find(|line| find_tag(line, 0, &[b"var"]).is_some())?;
    let mut rest = line.strip_suffix(name.as_slice())?;
    while let [before @ .., c] = rest
        && (is_space(*c) || *c == 0x0b)
    {
        rest = before;
    }
    *line = rest;
    Some(lines.join(&b"\n"[..]))
}
