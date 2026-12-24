use crate::doctrine::{Type, edit_annotations_ignoring};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

/// Assigns with "=" in the arrays of Doctrine annotations: "{a : 1}" -> "{a = 1}",
/// or with the configured operator.
#[derive(Clone)]
pub struct DoctrineAnnotationArrayAssignment {
    pub operator: Vec<u8>,
    /// The tags that are no annotations, None for the default ones.
    pub ignored_tags: Option<Vec<Vec<u8>>>,
}

impl Default for DoctrineAnnotationArrayAssignment {
    fn default() -> Self {
        DoctrineAnnotationArrayAssignment {
            operator: b"=".to_vec(),
            ignored_tags: None,
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(operator) = options.get("operator").and_then(Value::as_str) {
            let operator = if operator.is_empty() { "=" } else { operator };
            f.operator = operator.as_bytes().to_vec();
        }
        if let Some(tags) = options.get("ignored_tags").and_then(Value::as_strings) {
            f.ignored_tags = Some(tags.iter().map(|tag| tag.as_bytes().to_vec()).collect());
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_annotations_ignoring(s, self.ignored_tags.as_deref(), |tokens| {
            let mut scopes = Vec::new();
            for t in tokens {
                match t.kind {
                    Type::OpenParen | Type::OpenCurly => scopes.push(t.kind),
                    Type::CloseParen | Type::CloseCurly => {
                        scopes.pop();
                    }
                    Type::Colon | Type::Equals if scopes.last() == Some(&Type::OpenCurly) => {
                        t.content = self.operator.clone();
                    }
                    _ => {}
                }
            }
        })
    }
}
