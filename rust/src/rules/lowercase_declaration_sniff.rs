use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::is_exact_name;
use crate::stream::Stream;

/// Lowercases the keywords of control structures: "IF ($a)" -> "if ($a)".
pub struct LowercaseDeclarationSniff;

impl Fixer for LowercaseDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\LowercaseDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/ControlStructures/LowercaseDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        const KEYWORDS: &[&[u8]] = &[
            b"if", b"else", b"elseif", b"foreach", b"for", b"do", b"switch", b"while", b"try",
            b"catch", b"match",
        ];
        let mut changed = false;
        for i in 0..s.len() {
            let is_upper = s.at(i).value.iter().any(u8::is_ascii_uppercase);
            if is_upper && s.is_any_keyword(Some(i), KEYWORDS) && !is_exact_name(s, i) {
                let lower = s.at(i).value.to_ascii_lowercase();
                s.set_value(i, lower);
                changed = true;
            }
        }
        changed
    }
}
