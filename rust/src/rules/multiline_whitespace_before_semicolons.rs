use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes line breaks before a semicolon.
pub struct MultilineWhitespaceBeforeSemicolons;

impl Fixer for MultilineWhitespaceBeforeSemicolons {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Semicolon\MultilineWhitespaceBeforeSemicolonsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Semicolon/MultilineWhitespaceBeforeSemicolonsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // like PHP-CS-Fixer, stops after as many tokens as there were, removed ones included
        let count = s.len();
        let mut removed = 0;
        let mut i = 1;
        while i < s.len() && i + removed < count {
            if s.is_keyword(Some(i), b"const") {
                i = (i + 1..s.len())
                    .find(|&j| s.is_punct(Some(j), b";"))
                    .unwrap_or(i)
                    + 1;
                continue;
            }
            if !s.is_punct(Some(i), b";")
                || s.kind(i - 1) != Kind::Whitespace
                || !s.at(i - 1).has_newline()
            {
                i += 1;
                continue;
            }
            let follows_comment =
                i >= 2 && s.at(i - 2).is_comment() && matches!(s.at(i - 1).value[0], b'\n' | b'\r');
            if !follows_comment {
                s.remove_at(i - 1);
                removed += 1;
                changed = true;
                continue;
            }
            // the semicolon goes before the comment
            let code = s.prev_meaningful(i).filter(|&p| ends_value(s, p));
            if let Some(code) = code {
                let semicolon = s.at(i).clone();
                s.replace_range(i - 1, i, Vec::new());
                s.insert_at(code + 1, semicolon);
                removed += 2;
                changed = true;
            } else {
                i += 1;
            }
        }
        changed
    }
}

/// blink moves the semicolon behind the last such token, even into "$a['b']".
fn ends_value(s: &Stream, i: usize) -> bool {
    matches!(
        s.kind(i),
        Kind::Number | Kind::Ident | Kind::Variable | Kind::String
    ) || s.is_punct(Some(i), b")")
}
