mod lowercase_keywords;
mod no_trailing_whitespace;
mod single_blank_line_at_eof;

pub use lowercase_keywords::LowercaseKeywords;
pub use no_trailing_whitespace::NoTrailingWhitespace;
pub use single_blank_line_at_eof::SingleBlankLineAtEof;

use crate::fixer::Fixer;

pub fn all() -> Vec<Box<dyn Fixer>> {
    vec![
        Box::new(LowercaseKeywords),
        Box::new(NoTrailingWhitespace),
        Box::new(SingleBlankLineAtEof),
    ]
}
