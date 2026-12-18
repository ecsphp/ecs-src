use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// "\true" -> "true"
pub struct RemoveSlashFromNativeConstant;

impl Fixer for RemoveSlashFromNativeConstant {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\ConstantNotation\RemoveSlashFromNativeConstantFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}ConstantNotation/RemoveSlashFromNativeConstantFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let slashes: Vec<usize> = (0..s.len()).filter(|&i| is_redundant(s, i)).collect();
        for &i in slashes.iter().rev() {
            s.remove_at(i);
        }
        !slashes.is_empty()
    }
}

fn is_redundant(s: &Stream, i: usize) -> bool {
    if !s.is_punct(Some(i), b"\\") {
        return false;
    }
    let is_constant = |next: &usize| {
        let names: [&[u8]; 3] = [b"true", b"false", b"null"];
        s.kind(*next) == Kind::Ident
            && names
                .iter()
                .any(|name| s.at(*next).value.eq_ignore_ascii_case(name))
    };
    let Some(name) = s.next_non_whitespace(i).filter(is_constant) else {
        return false;
    };
    let before = s.prev_non_whitespace(i);
    !before.is_some_and(|p| s.kind(p) == Kind::Ident)
        && !s.is_punct(before, b"\\")
        && !s.is_punct(s.next_non_whitespace(name), b"\\")
}
