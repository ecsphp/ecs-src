use crate::doctrine::{Type, edit_annotations};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Assigns with "=" in the arrays of Doctrine annotations: "{a : 1}" -> "{a = 1}".
pub struct DoctrineAnnotationArrayAssignment;

impl Fixer for DoctrineAnnotationArrayAssignment {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationArrayAssignmentFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}DoctrineAnnotation/DoctrineAnnotationArrayAssignmentFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_annotations(s, |tokens| {
            let mut scopes = Vec::new();
            for t in tokens {
                match t.kind {
                    Type::OpenParen | Type::OpenCurly => scopes.push(t.kind),
                    Type::CloseParen | Type::CloseCurly => {
                        scopes.pop();
                    }
                    Type::Colon if scopes.last() == Some(&Type::OpenCurly) => {
                        t.content = b"=".to_vec();
                    }
                    _ => {}
                }
            }
        })
    }
}
