use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts the operator of a lone increment first: "$i++;" -> "++$i;".
pub struct IncrementStyle;

impl Fixer for IncrementStyle {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\IncrementStyleFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/IncrementStyleFixer.php")
    }

    fn priority(&self) -> i32 {
        15
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_any_punct(Some(i), &[b"++", b"--"])
                || !s.is_any_punct(s.next_meaningful(i), &[b";", b")"])
            {
                continue;
            }
            if !follows_operand(s, i) {
                continue;
            }
            let Some(start) = operand_start(s, i).filter(|&start| starts_statement(s, start))
            else {
                continue;
            };
            let operator: Token = s.at(i).clone();
            s.remove_and_merge_space(i);
            s.insert_at(start, operator);
            changed = true;
        }
        changed
    }
}

/// Not the call in "foo()++"
fn follows_operand(s: &Stream, i: usize) -> bool {
    s.prev_meaningful(i).is_some_and(|p| {
        matches!(s.kind(p), Kind::Ident | Kind::Variable) || s.is_any_punct(Some(p), &[b"]", b"}"])
    })
}

/// The first token of the variable, property or offset that ends before i.
fn operand_start(s: &Stream, i: usize) -> Option<usize> {
    let mut j = i;
    loop {
        j = s.prev_meaningful(j)?;
        if s.kind(j) == Kind::Variable {
            break;
        }
        if s.is_any_punct(Some(j), &[b")", b"]", b"}"]) {
            j = s.match_backward(j)?;
        } else if s.kind(j) != Kind::Ident
            && !s.at(j).is(Kind::Keyword, b"static")
            && !s.is_any_punct(Some(j), &[b"->", b"?->", b"::", b"\\"])
        {
            return None;
        }
    }
    let Some(prev) = s.prev_meaningful(j) else {
        return Some(j);
    };
    if s.at(prev).is(Kind::Variable, b"$") {
        return operand_start(s, j);
    }
    if s.is_any_punct(Some(prev), &[b"->", b"?->"]) {
        return operand_start(s, prev);
    }
    if !s.is_punct(Some(prev), b"::") {
        return Some(j);
    }
    let is_class_name = |k: usize| s.kind(k) == Kind::Ident || s.at(k).is(Kind::Keyword, b"static");
    if !s.prev_meaningful(prev).is_some_and(is_class_name) {
        return operand_start(s, prev);
    }
    let before = (0..prev)
        .rev()
        .find(|&k| !is_class_name(k) && !s.is_punct(Some(k), b"\\"))?;
    s.next_meaningful(before)
}

fn starts_statement(s: &Stream, start: usize) -> bool {
    s.prev_meaningful(start).is_some_and(|p| {
        s.kind(p) == Kind::OpenTag || s.is_any_punct(Some(p), &[b";", b"{", b"}", b")"])
    })
}
