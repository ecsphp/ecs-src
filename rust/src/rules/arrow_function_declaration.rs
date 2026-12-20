use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::function_body::through_first_break;
use crate::interpolation::code_tokens;
use crate::stream::Stream;

/// Puts one space after "fn" and around its arrow: "fn($a)=>$a" -> "fn ($a) => $a".
pub struct ArrowFunctionDeclaration;

impl Fixer for ArrowFunctionDeclaration {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Functions\ArrowFunctionDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Functions/ArrowFunctionDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            if !s.is_keyword(Some(i), b"fn") {
                continue;
            }
            if let Some(arrow) = arrow_of(s, i) {
                changed |= single_space(s, arrow);
                if let Some(before) = s.prev_non_whitespace(arrow) {
                    changed |= single_space(s, before);
                }
            }
            changed |= single_space(s, i);
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The "=>" of the arrow function at i.
fn arrow_of(s: &Stream, i: usize) -> Option<usize> {
    let mut open = s.next_meaningful(i)?;
    if s.is_punct(Some(open), b"&") {
        open = s.next_meaningful(open)?;
    }
    let close = s
        .match_forward(open)
        .filter(|_| s.is_punct(Some(open), b"("))?;
    s.next_punct(close, &[b"=>", b";", b"{"])
        .filter(|&arrow| s.is_punct(Some(arrow), b"=>"))
}

/// Makes the gap after i one space. The line break of a line comment stays.
fn single_space(s: &mut Stream, i: usize) -> bool {
    let Some(gap) = s.tokens().get(i + 1) else {
        return false;
    };
    let mut want = Vec::new();
    if s.at(i).is_line_comment() {
        want.extend_from_slice(through_first_break(&gap.value));
    }
    want.push(b' ');
    set_space_after(s, i, &want)
}
