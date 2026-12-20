use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Starts line comments with "//": "# note" -> "// note".
pub struct InlineCommentSniff;

impl Fixer for InlineCommentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\InlineCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PEAR/Sniffs/Commenting/InlineCommentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let v = &s.at(i).value;
            if s.kind(i) != Kind::Comment || !v.starts_with(b"#") {
                continue;
            }
            let text = v.iter().position(|c| !matches!(c, b'#' | b' '));
            let text = &v[text.unwrap_or(v.len())..];
            s.set_value(i, [b"// ", text].concat());
            changed = true;
        }
        changed
    }
}
