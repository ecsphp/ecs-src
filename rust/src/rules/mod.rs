mod constant_case;
mod lowercase_keywords;
mod lowercase_static_reference;
mod magic_constant_casing;
mod no_leading_namespace_whitespace;
mod no_singleline_whitespace_before_semicolons;
mod no_trailing_whitespace;
mod no_whitespace_in_blank_line;
mod single_blank_line_at_eof;

pub use constant_case::ConstantCase;
pub use lowercase_keywords::LowercaseKeywords;
pub use lowercase_static_reference::LowercaseStaticReference;
pub use magic_constant_casing::MagicConstantCasing;
pub use no_leading_namespace_whitespace::NoLeadingNamespaceWhitespace;
pub use no_singleline_whitespace_before_semicolons::NoSinglelineWhitespaceBeforeSemicolons;
pub use no_trailing_whitespace::NoTrailingWhitespace;
pub use no_whitespace_in_blank_line::NoWhitespaceInBlankLine;
pub use single_blank_line_at_eof::SingleBlankLineAtEof;

use crate::fixer::Fixer;

pub fn all() -> Vec<Box<dyn Fixer>> {
    vec![
        Box::new(ConstantCase::default()),
        Box::new(LowercaseKeywords),
        Box::new(LowercaseStaticReference),
        Box::new(MagicConstantCasing),
        Box::new(NoLeadingNamespaceWhitespace),
        Box::new(NoSinglelineWhitespaceBeforeSemicolons),
        Box::new(NoTrailingWhitespace),
        Box::new(NoWhitespaceInBlankLine),
        Box::new(SingleBlankLineAtEof),
    ]
}
