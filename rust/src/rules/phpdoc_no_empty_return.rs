use crate::docblock::remove_doc_lines;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::trim_space;

/// Removes a "@return void" or "@return null" tag.
pub struct PhpdocNoEmptyReturn;

impl Fixer for PhpdocNoEmptyReturn {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocNoEmptyReturnFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocNoEmptyReturnFixer.php")
    }

    fn priority(&self) -> i32 {
        4
    }

    fn fix(&self, s: &mut Stream) -> bool {
        remove_doc_lines(s, |line| is_empty_return(trim_space(&line.content)))
    }
}

/// "null|string" is a real type, so the type has to end after void or null.
fn is_empty_return(line: &[u8]) -> bool {
    let is_space = |c: &u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c');
    let mut words = line.split(is_space).filter(|word| !word.is_empty());
    words
        .next()
        .is_some_and(|tag| tag.eq_ignore_ascii_case(b"@return"))
        && words
            .next()
            .is_some_and(|ty| ty.eq_ignore_ascii_case(b"void") || ty.eq_ignore_ascii_case(b"null"))
}
