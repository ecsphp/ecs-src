use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Converts tabs in indentation to four spaces.
pub struct IndentationType;

impl Fixer for IndentationType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\IndentationTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/IndentationTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        50
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if !t.value.contains(&b'\t') || !t.is_trivia() {
                continue;
            }
            let v = expand_tabs(&t.value, t.kind == Kind::Whitespace);
            if v != t.value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// Expands the leading tabs of each line but the first, or all tabs of it.
fn expand_tabs(v: &[u8], all: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let (mut in_first_line, mut in_indent) = (true, false);
    for &c in v {
        in_indent = c == b'\n' || (in_indent && matches!(c, b' ' | b'\t'));
        in_first_line &= c != b'\n';
        if c == b'\t' && !in_first_line && (in_indent || all) {
            out.extend_from_slice(b"    ");
        } else {
            out.push(c);
        }
    }
    out
}
