use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{edit_tagged_comments, find_tag, is_word, skip, skip_space};
use crate::token::Kind;

/// "/** @var int */ $a = 1;" -> "/** @var int $a */ $a = 1;"
pub struct AddMissingVarName;

impl Fixer for AddMissingVarName {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\AddMissingVarNameFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/AddMissingVarNameFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            let v = &s.at(i).value;
            let type_end = type_without_name(v)?;
            let variable = s
                .next_meaningful(i)
                .filter(|&n| s.kind(n) == Kind::Variable)?;
            if s.is_any_punct(s.next_meaningful(variable), &[b"->", b"?->"]) {
                return None;
            }
            Some([&v[..type_end], b" ", &s.at(variable).value, &v[type_end..]].concat())
        })
    }
}

/// End of the type in "/** @var Type */".
fn type_without_name(v: &[u8]) -> Option<usize> {
    let (start, tag_end) = find_tag(v, 0, &[b"var"])?;
    if &v[..start] != b"/** " || v.get(tag_end) != Some(&b' ') {
        return None;
    }
    let is_type = |c: u8| matches!(c, b'\\' | b'|' | b'[' | b']' | b'&' | b'-') || is_word(c);
    let end = skip(v, tag_end + 1, is_type);
    let is_last = end > tag_end + 1 && &v[skip_space(v, end)?..] == b"*/";
    is_last.then_some(end)
}
