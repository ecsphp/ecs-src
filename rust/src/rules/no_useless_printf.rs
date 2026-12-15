use crate::calls::{space, unwrap_call};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

use super::plain_format_call;

/// Prints text that has no format with "print".
pub struct NoUselessPrintf;

impl Fixer for NoUselessPrintf {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\NoUselessPrintfFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/NoUselessPrintfFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (1..s.len()).rev() {
            if let Some((open, close)) = plain_format_call(s, i, b"printf") {
                unwrap_call(s, i, open, close);
                s.insert_slice_at(i, vec![Token::new(Kind::Keyword, b"print"), space()]);
                changed = true;
            }
        }
        changed
    }
}
