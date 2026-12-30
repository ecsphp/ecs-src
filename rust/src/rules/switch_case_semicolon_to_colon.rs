use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Ends a switch case with ":" instead of ";". Enum cases are left alone.
pub struct SwitchCaseSemicolonToColon;

impl Fixer for SwitchCaseSemicolonToColon {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\SwitchCaseSemicolonToColonFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/SwitchCaseSemicolonToColonFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_any_word(&[b"case", b"default"])
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if !(s.is_keyword(Some(i), b"case") || s.is_keyword(Some(i), b"default"))
                || s.in_class_like_body(i)
            {
                continue;
            }
            if let Some(end) = terminating_semicolon(s, i) {
                s.set_value(end, b":");
                changed = true;
            }
        }
        changed
    }
}

/// The ";" that ends the case label at i, past ternaries; None when ":" ends it.
fn terminating_semicolon(s: &Stream, i: usize) -> Option<usize> {
    let mut ternary = 0;
    let mut j = i;
    while j + 1 < s.len() {
        j += 1;
        let t = s.at(j);
        if t.kind != Kind::Punct {
            continue;
        }
        match t.value.as_slice() {
            b"?" => ternary += 1,
            b":" if ternary > 0 => ternary -= 1,
            b";" if ternary == 0 => return Some(j),
            b":" | b"}" => return None,
            b"(" | b"[" | b"{" => j = s.match_forward(j)?,
            _ => {}
        }
    }
    None
}
