use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// "readonly final class" -> "final readonly class"
pub struct ClassKeywordOrder;

impl Fixer for ClassKeywordOrder {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\ClassKeywordOrderSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/ClassKeywordOrderSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for class in (0..s.len()).rev() {
            if !s.is_keyword(Some(class), b"class") || s.is_anonymous_class(class) {
                continue;
            }
            let mut modifiers = Vec::new();
            let mut prev = s.prev_meaningful(class);
            while let Some(p) =
                prev.filter(|_| s.is_any_keyword(prev, &[b"abstract", b"final", b"readonly"]))
            {
                modifiers.insert(0, p);
                prev = s.prev_meaningful(p);
            }
            let words: Vec<Vec<u8>> = modifiers
                .iter()
                .map(|&i| s.at(i).value.to_ascii_lowercase())
                .collect();
            let mut sorted = words.clone();
            sorted.sort_by_key(|word| word == b"readonly");
            if words == sorted {
                continue;
            }
            for &i in modifiers.iter().rev() {
                s.remove_at(i);
                if s.kind(i) == Kind::Whitespace {
                    s.remove_at(i);
                }
            }
            for word in sorted.into_iter().rev() {
                s.insert_at(modifiers[0], Token::new(Kind::Whitespace, b" "));
                s.insert_at(modifiers[0], Token::new(Kind::Keyword, word));
            }
            changed = true;
        }
        changed
    }
}
