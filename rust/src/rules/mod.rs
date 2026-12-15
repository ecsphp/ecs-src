mod blank_line_after_opening_tag;
mod constant_case;
mod elseif;
mod full_opening_tag;
mod linebreak_after_opening_tag;
mod lowercase_cast;
mod lowercase_keywords;
mod lowercase_static_reference;
mod magic_constant_casing;
mod magic_method_casing;
mod no_leading_namespace_whitespace;
mod no_singleline_whitespace_before_semicolons;
mod no_trailing_whitespace;
mod no_whitespace_in_blank_line;
mod object_operator_without_whitespace;
mod semicolon_after_instruction;
mod short_scalar_cast;
mod single_blank_line_at_eof;
mod standardize_not_equals;

pub use blank_line_after_opening_tag::BlankLineAfterOpeningTag;
pub use constant_case::ConstantCase;
pub use elseif::Elseif;
pub use full_opening_tag::FullOpeningTag;
pub use linebreak_after_opening_tag::LinebreakAfterOpeningTag;
pub use lowercase_cast::LowercaseCast;
pub use lowercase_keywords::LowercaseKeywords;
pub use lowercase_static_reference::LowercaseStaticReference;
pub use magic_constant_casing::MagicConstantCasing;
pub use magic_method_casing::MagicMethodCasing;
pub use no_leading_namespace_whitespace::NoLeadingNamespaceWhitespace;
pub use no_singleline_whitespace_before_semicolons::NoSinglelineWhitespaceBeforeSemicolons;
pub use no_trailing_whitespace::NoTrailingWhitespace;
pub use no_whitespace_in_blank_line::NoWhitespaceInBlankLine;
pub use object_operator_without_whitespace::ObjectOperatorWithoutWhitespace;
pub use semicolon_after_instruction::SemicolonAfterInstruction;
pub use short_scalar_cast::ShortScalarCast;
pub use single_blank_line_at_eof::SingleBlankLineAtEof;
pub use standardize_not_equals::StandardizeNotEquals;

use crate::fixer::Fixer;

pub fn all() -> Vec<Box<dyn Fixer>> {
    vec![
        Box::new(BlankLineAfterOpeningTag),
        Box::new(ConstantCase::default()),
        Box::new(Elseif),
        Box::new(FullOpeningTag),
        Box::new(LinebreakAfterOpeningTag),
        Box::new(LowercaseCast),
        Box::new(LowercaseKeywords),
        Box::new(LowercaseStaticReference),
        Box::new(MagicConstantCasing),
        Box::new(MagicMethodCasing),
        Box::new(NoLeadingNamespaceWhitespace),
        Box::new(NoSinglelineWhitespaceBeforeSemicolons),
        Box::new(NoTrailingWhitespace),
        Box::new(NoWhitespaceInBlankLine),
        Box::new(ObjectOperatorWithoutWhitespace),
        Box::new(SemicolonAfterInstruction),
        Box::new(ShortScalarCast),
        Box::new(SingleBlankLineAtEof),
        Box::new(StandardizeNotEquals),
    ]
}
