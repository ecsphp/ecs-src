use crate::fixer::{Fixer, SOURCE_BASE};
use crate::lexer::parse_integer;
use crate::stream::Stream;
use crate::token::Kind;

/// Replaces a "continue" that targets a switch with "break".
pub struct SwitchContinueToBreak;

impl Fixer for SwitchContinueToBreak {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\SwitchContinueToBreakFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/SwitchContinueToBreakFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        let x = s.index();
        x.has_word(b"continue") && x.has_word(b"switch")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.is_keyword(Some(i), b"continue")
                && let Some(level) = continue_level(s, i)
                && targets_switch(s, i, level)
            {
                s.set_value(i, b"break");
                changed = true;
            }
        }
        changed
    }
}

/// The level of "continue;" or "continue 2;".
fn continue_level(s: &Stream, i: usize) -> Option<i64> {
    let next = s.next_meaningful(i)?;
    if s.is_punct(Some(next), b";") {
        return Some(1);
    }
    if s.kind(next) != Kind::Number || !s.is_punct(s.next_meaningful(next), b";") {
        return None;
    }
    // "continue 0" acts like "continue 1"
    parse_integer(&s.at(next).value).map(|level| level.max(1))
}

/// The level-th loop or switch around i is a switch.
fn targets_switch(s: &Stream, i: usize, mut level: i64) -> bool {
    let mut depth = 0;
    for j in (0..i).rev() {
        if s.is_punct(Some(j), b"}") {
            depth += 1;
        } else if s.is_punct(Some(j), b"{") {
            if depth > 0 {
                depth -= 1;
                continue;
            }
            let Some(owner) = s.brace_owner(j) else {
                continue;
            };
            match s.at(owner).value.to_ascii_lowercase().as_slice() {
                b"class" | b"interface" | b"trait" | b"enum" | b"function" => return false,
                b"switch" if level == 1 => return true,
                b"switch" | b"for" | b"foreach" | b"while" | b"do" => level -= 1,
                _ => {}
            }
            if level == 0 {
                return false;
            }
        }
    }
    false
}
