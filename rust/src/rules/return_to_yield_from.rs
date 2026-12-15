use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Yields the array that a function with the return type "iterable" returns.
pub struct ReturnToYieldFrom;

impl Fixer for ReturnToYieldFrom {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\ReturnToYieldFromFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/ReturnToYieldFromFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.is_keyword(Some(i), b"return") && returns_iterable_array(s, i) {
                s.set(i, Token::new(Kind::Keyword, b"yield from"));
                changed = true;
            }
        }
        changed
    }
}

/// The return at i is the last statement of its function.
fn returns_iterable_array(s: &Stream, i: usize) -> bool {
    let array = s.next_meaningful(i);
    let open = if s.is_keyword(array, b"array") {
        array.and_then(|array| s.next_punct(array, &[b"("]))
    } else {
        array.filter(|_| s.is_punct(array, b"["))
    };
    let mut end = open.and_then(|open| s.match_forward(open));
    while let Some(i) = end {
        end = s.next_meaningful(i);
        if !s.is_punct(end, b";") {
            break;
        }
    }
    let Some(return_type) = end
        .filter(|_| s.is_punct(end, b"}"))
        .and_then(|end| s.match_backward(end))
        .and_then(|start| s.prev_meaningful(start))
    else {
        return false;
    };
    s.kind(return_type) == Kind::Ident
        && s.at(return_type).value.eq_ignore_ascii_case(b"iterable")
        && s.prev_meaningful(return_type)
            .is_some_and(|colon| s.is_punct(Some(colon), b":") && s.is_return_type_colon(colon))
}
