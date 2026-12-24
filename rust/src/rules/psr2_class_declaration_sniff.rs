use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_classes::{Class, place_brace, place_closer, space_declaration};
use crate::phpcs_fixer::fix_file;
use crate::sniff_options::size;
use crate::stream::Stream;

/// Like PearClassDeclarationSniff, and checks the space in the declaration, the
/// interfaces over several lines and the place of the closing brace.
#[derive(Clone, Copy)]
pub struct Psr2ClassDeclarationSniff {
    pub indent: usize,
}

impl Default for Psr2ClassDeclarationSniff {
    fn default() -> Self {
        Self { indent: 4 }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            indent: size(options, "indent", self.indent),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for mut class in (0..f.len()).filter_map(|i| Class::named_at(f, i)) {
                class.indent = self.indent;
                place_brace(f, &class);
                space_declaration(f, &class);
                place_closer(f, class.open);
            }
        })
    }
}
