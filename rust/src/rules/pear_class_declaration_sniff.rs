use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_classes::{Class, place_brace};
use crate::phpcs_fixer::fix_file;
use crate::stream::Stream;

/// Puts the opening brace of a class alone on the line after the declaration.
pub struct PearClassDeclarationSniff;

impl Fixer for PearClassDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Classes\ClassDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PEAR/Sniffs/Classes/ClassDeclarationSniff.php")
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
            }
        })
    }
}
