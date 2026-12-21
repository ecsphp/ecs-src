use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Replaces a print statement with echo.
pub struct NoMixedEchoPrint;

impl Fixer for NoMixedEchoPrint {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\NoMixedEchoPrintFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/NoMixedEchoPrintFixer.php")
    }

    fn priority(&self) -> i32 {
        -10
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"print")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.is_keyword(Some(i), b"print") && starts_statement(s, i) {
                s.set_value(i, b"echo");
                changed = true;
            }
        }
        changed
    }
}

/// "$x = print 'a'" uses print as an expression.
fn starts_statement(s: &Stream, i: usize) -> bool {
    s.prev_non_whitespace(i).is_some_and(|p| {
        let t = s.at(p);
        t.kind == Kind::OpenTag
            || (t.kind == Kind::Punct && matches!(t.value.as_slice(), b";" | b"{" | b"}" | b")"))
            || s.is_keyword(Some(p), b"else")
    })
}
