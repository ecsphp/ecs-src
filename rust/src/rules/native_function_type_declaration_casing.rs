use super::native_type_declaration_casing::NativeTypeDeclarationCasing;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Lowercases native types in the signature of a function.
pub struct NativeFunctionTypeDeclarationCasing;

impl Fixer for NativeFunctionTypeDeclarationCasing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\NativeFunctionTypeDeclarationCasingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/NativeFunctionTypeDeclarationCasingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        NativeTypeDeclarationCasing.fix(s)
    }
}
