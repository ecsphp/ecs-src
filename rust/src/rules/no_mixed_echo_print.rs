use crate::array_items::opens_array;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Replaces a print statement with echo, or with print an echo of one argument.
#[derive(Clone, Copy, Default)]
pub struct NoMixedEchoPrint {
    pub print: bool,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("use").and_then(Value::as_str) {
            f.print = v == "print";
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        let from: &[u8] = if self.print { b"echo" } else { b"print" };
        s.index().has_word(from)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let (from, to): (&[u8], &[u8]) = if self.print {
            (b"echo", b"print")
        } else {
            (b"print", b"echo")
        };
        let mut changed = false;
        for i in 0..s.len() {
            if !s.is_keyword(Some(i), from) {
                continue;
            }
            let is_replaced = if self.print {
                has_single_argument(s, i)
            } else {
                starts_statement(s, i)
            };
            if is_replaced {
                s.set_value(i, to);
                changed = true;
            }
        }
        changed
    }
}

/// The echo at i has no comma up to its ";" or close tag, outside parentheses
/// and array literals.
fn has_single_argument(s: &Stream, i: usize) -> bool {
    let is_end = |j: &usize| s.kind(*j) == Kind::CloseTag || s.is_punct(Some(*j), b";");
    let end = (i + 1..s.len()).find(is_end).unwrap_or(s.len());
    let Some(mut j) = s.next_meaningful(i) else {
        return true;
    };
    while j < end {
        if s.is_punct(Some(j), b"(") || opens_array(s, j) {
            match s.match_forward(j) {
                Some(close) => j = close,
                None => return true,
            }
        }
        if s.is_punct(Some(j), b",") {
            return false;
        }
        j += 1;
    }
    true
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
