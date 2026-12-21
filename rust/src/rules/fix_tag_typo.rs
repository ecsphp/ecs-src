use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{edit_tagged_comments, ends_word, find_tag};

/// "@params int $a" -> "@param int $a"
pub struct FixTagTypo;

impl Fixer for FixTagTypo {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\FixTagTypoFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/FixTagTypoFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            let mut v = s.at(i).value.to_vec();
            let mut from = 0;
            while let Some((_, end)) = find_tag(&v, from, &[b"param", b"return", b"var"]) {
                if v.get(end) == Some(&b's') && ends_word(&v, end + 1) {
                    v.remove(end);
                }
                from = end;
            }
            Some(v)
        })
    }
}
