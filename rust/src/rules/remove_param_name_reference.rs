use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{edit_tagged_comments, find, skip, variable_end};

/// "@param int &$a" -> "@param int $a"
pub struct RemoveParamNameReference;

impl Fixer for RemoveParamNameReference {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\RemoveParamNameReferenceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/RemoveParamNameReferenceFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            let mut v = s.at(i).value.to_vec();
            let mut from = 0;
            while let Some(tag) = find(&v, from, b"@param") {
                from = tag + 6;
                let line_end = skip(&v, from, |c| c != b'\n');
                let is_reference = |&i: &usize| v[i] == b'&' && variable_end(&v, i + 1).is_some();
                if let Some(reference) = (from..line_end).find(is_reference) {
                    v.remove(reference);
                    from = reference + 1;
                }
            }
            Some(v)
        })
    }
}
