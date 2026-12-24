use crate::doctrine::{
    Token, Type, edit_annotations_ignoring, ignored_tags_option, next_meaningful,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

/// Removes the empty parentheses of Doctrine annotations: "@Foo()" -> "@Foo",
/// or with the syntax "with_braces" adds them where there are none.
#[derive(Clone, Default)]
pub struct DoctrineAnnotationBraces {
    pub with_braces: bool,
    pub ignored_tags: Option<Vec<Vec<u8>>>,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(syntax) = options.get("syntax").and_then(Value::as_str) {
            f.with_braces = syntax == "with_braces";
        }
        if let Some(tags) = ignored_tags_option(options) {
            f.ignored_tags = Some(tags);
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_annotations_ignoring(s, self.ignored_tags.as_deref(), |tokens| {
            if self.with_braces {
                return add_braces(tokens);
            }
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

fn add_braces(tokens: &mut Vec<Token>) {
    let mut i = 0;
    while i < tokens.len() {
        let has_braces =
            next_meaningful(tokens, i + 1).is_some_and(|open| tokens[open].kind == Type::OpenParen);
        if tokens[i].kind == Type::At && !has_braces {
            let at = (i + 2).min(tokens.len());
            let brace = |kind, content: &[u8]| Token {
                kind,
                content: content.to_vec(),
            };
            tokens.insert(at, brace(Type::CloseParen, b")"));
            tokens.insert(at, brace(Type::OpenParen, b"("));
        }
        i += 1;
    }
}
