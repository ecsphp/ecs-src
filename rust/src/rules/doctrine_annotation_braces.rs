use crate::doctrine::{Type, edit_annotations, next_meaningful};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Removes the empty parentheses of Doctrine annotations: "@Foo()" -> "@Foo".
pub struct DoctrineAnnotationBraces;

impl Fixer for DoctrineAnnotationBraces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationBracesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}DoctrineAnnotation/DoctrineAnnotationBracesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_annotations(s, |tokens| {
            for i in 0..tokens.len() {
                if tokens[i].kind != Type::At {
                    continue;
                }
                let open = next_meaningful(tokens, i + 1);
                let close = open.and_then(|open| next_meaningful(tokens, open));
                if let (Some(open), Some(close)) = (open, close)
                    && tokens[open].kind == Type::OpenParen
                    && tokens[close].kind == Type::CloseParen
                {
                    for t in &mut tokens[i + 2..=close] {
                        t.content.clear();
                    }
                }
            }
        })
    }
}
