use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Writes the echo tag in full: "<?= $a ?>" -> "<?php echo $a ?>".
pub struct EchoTagSyntax;

impl Fixer for EchoTagSyntax {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpTag\EchoTagSyntaxFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpTag/EchoTagSyntaxFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if !s.at(i).is(Kind::OpenTag, b"<?=") {
                continue;
            }
            let mut tag = vec![
                Token::new(Kind::OpenTag, b"<?php"),
                Token::new(Kind::Whitespace, b" "),
                Token::new(Kind::Keyword, b"echo"),
            ];
            if i + 1 >= s.len() || s.kind(i + 1) != Kind::Whitespace {
                tag.push(Token::new(Kind::Whitespace, b" "));
            }
            s.replace_range(i, i, tag);
            changed = true;
        }
        changed
    }
}
