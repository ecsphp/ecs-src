use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_classes::{Class, place_brace, place_closer, space_declaration};
use crate::phpcs_fixer::fix_file;
use crate::stream::Stream;

/// Like PearClassDeclarationSniff, and checks the space in the declaration, the
/// interfaces over several lines and the place of the closing brace.
pub struct Psr2ClassDeclarationSniff;

impl Fixer for Psr2ClassDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Classes\ClassDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/Classes/ClassDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for class in (0..f.len()).filter_map(|i| Class::named_at(f, i)) {
                place_brace(f, &class);
                space_declaration(f, &class);
                place_closer(f, class.open);
            }
        })
    }
}
