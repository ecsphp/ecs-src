use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;

/// Uses the short form of casts: "(boolean)" -> "(bool)", "(integer)" -> "(int)".
pub struct ShortFormTypeKeywordsSniff;

impl Fixer for ShortFormTypeKeywordsSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Keywords\ShortFormTypeKeywordsSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Keywords/ShortFormTypeKeywordsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let Some(name) = s.phpcs_cast_type_at(i) else {
                continue;
            };
            let short: &[u8] = match s.at(name).value.to_ascii_lowercase().as_slice() {
                b"boolean" => b"bool",
                b"integer" => b"int",
                _ => continue,
            };
            s.set_value(name, short);
            changed = true;
        }
        changed
    }
}
