use super::single_import_per_statement::split_list;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Splits a trait use: "use A, B;" -> "use A; use B;", one per line.
pub struct SingleTraitInsertPerStatement;

impl Fixer for SingleTraitInsertPerStatement {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\SingleTraitInsertPerStatementFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/SingleTraitInsertPerStatementFixer.php")
    }

    fn priority(&self) -> i32 {
        36
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            changed |= s.is_keyword(Some(i), b"use") && s.in_class_like_body(i) && split_list(s, i);
        }
        changed
    }
}
