use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{edit_tagged_comments, open_doc_comment};
use crate::token::Kind;

/// "/* @var int $a */" -> "/** @var int $a */"
pub struct DoubleAsteriskInlineVar;

impl Fixer for DoubleAsteriskInlineVar {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\DoubleAsteriskInlineVarFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/DoubleAsteriskInlineVarFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            open_doc_comment(&s.at(i).value).filter(|_| s.kind(i) == Kind::Comment)
        })
    }
}
