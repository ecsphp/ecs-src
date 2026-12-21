use crate::calls::{arguments, called_as, ident, is_global_call, punct, relex};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Turns "strpos($a, $b) === 0" into "str_starts_with($a, $b)" and
/// "strpos($a, $b) !== false" into "str_contains($a, $b)".
pub struct ModernizeStrpos;

impl Fixer for ModernizeStrpos {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\ModernizeStrposFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/ModernizeStrposFixer.php")
    }

    fn priority(&self) -> i32 {
        37
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_any_word(&[b"strpos", b"stripos"])
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in called_as(s, b"strpos").into_iter().rev() {
            if !is_global_call(s, i) {
                continue;
            }
            let open = s.next_meaningful(i);
            let Some((open, close)) = open.and_then(|open| Some((open, s.match_forward(open)?)))
            else {
                continue;
            };
            if arguments(s, open, close).len() != 2 {
                continue;
            }
            let comparison = comparison(s, i, Stream::prev_meaningful)
                .or_else(|| comparison(s, close, Stream::next_meaningful));
            if let Some((operator, operand)) = comparison {
                fix_call(s, i, operator, operand);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The "===" or "!==" next to the call, and the 0 or false behind it.
fn comparison(
    s: &Stream,
    i: usize,
    next: fn(&Stream, usize) -> Option<usize>,
) -> Option<(usize, usize)> {
    const BINDS_STRONGER: &[&[u8]] = &[
        b"--", b"++", b">=", b"<=", b"**", b"<<", b">>", b"!", b"%", b"*", b"+", b"-", b".", b"/",
        b"<", b">", b"~",
    ];
    let mut operator = next(s, i)?;
    if s.is_punct(Some(operator), b"\\") {
        operator = next(s, operator)?;
    }
    if !s.is_any_punct(Some(operator), &[b"===", b"!=="]) {
        return None;
    }
    let operand = next(s, operator)?;
    let is_compared =
        s.at(operand).is(Kind::Number, b"0") || s.at(operand).value.eq_ignore_ascii_case(b"false");
    let after = next(s, operand);
    let belongs_to_other =
        s.is_any_punct(after, BINDS_STRONGER) || s.is_keyword(after, b"instanceof");
    (is_compared && !belongs_to_other).then_some((operator, operand))
}

fn fix_call(s: &mut Stream, name: usize, operator: usize, operand: usize) {
    let is_same = s.is_punct(Some(operator), b"===");
    let is_false = s.kind(operand) == Kind::Ident;
    let function: &[u8] = if is_false {
        b"str_contains"
    } else {
        b"str_starts_with"
    };
    s.clear_and_merge_space(operator);
    s.clear_and_merge_space(operand);
    s.clear_and_merge_space(name);
    s.insert_at(name, ident(function));
    if is_same == is_false {
        let slash = s
            .prev_meaningful(name)
            .filter(|&p| s.is_punct(Some(p), b"\\"));
        s.insert_at(slash.unwrap_or(name), punct(b"!"));
    }
}
