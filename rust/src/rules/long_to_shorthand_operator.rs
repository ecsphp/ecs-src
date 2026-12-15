use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part};

/// Uses the short assignment: "$a = $a + 1;" -> "$a += 1;".
pub struct LongToShorthandOperator;

impl Fixer for LongToShorthandOperator {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\LongToShorthandOperatorFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/LongToShorthandOperatorFixer.php")
    }

    fn priority(&self) -> i32 {
        17
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_punct(Some(i), b"=")
                && let Some(operator) = repeated_operator(s, i)
            {
                let assignment = [s.at(operator).value.as_slice(), b"="].concat();
                s.set_value(i, assignment);
                s.replace_range(i + 1, operator, Vec::new());
                changed = true;
            }
            i += 1;
        }
        changed
    }
}

/// The operator in "$a = $a + 1;", for the "=" at i.
fn repeated_operator(s: &Stream, i: usize) -> Option<usize> {
    const OPERATORS: &[&[u8]] = &[b"+", b"-", b"*", b"/", b".", b"%", b"&", b"|", b"^"];
    let target_end = s.prev_meaningful(i)?;
    let target = target_start(s, target_end)?;
    let source = s.next_meaningful(i)?;
    let source_end = chain_end(s, source)?;
    let meaningful = |from: usize, to: usize| {
        let tokens = s.tokens()[from..=to].iter();
        tokens
            .filter(|t| !t.is_trivia())
            .map(|t| (t.kind, &t.value))
    };
    if chain_end(s, target) != Some(target_end)
        || !meaningful(target, target_end).eq(meaningful(source, source_end))
    {
        return None;
    }
    let operator = s.next_meaningful(source_end)?;
    let mut operand = s.next_meaningful(operator)?;
    if matches!(s.at(operand).part, Part::Head) {
        operand = string_end(s, operand)?;
    }
    let is_operand = matches!(
        s.kind(operand),
        Kind::Variable | Kind::Number | Kind::String | Kind::Ident
    );
    let is_short = s.is_any_punct(Some(operator), OPERATORS)
        && is_operand
        && s.is_punct(s.next_meaningful(operand), b";")
        && !s.has_comment(i, operator);
    is_short.then_some(operator)
}

/// The variable that starts the assigned "$a->b['c']" ending at end.
fn target_start(s: &Stream, end: usize) -> Option<usize> {
    let mut start = end;
    let mut next = Some(end);
    while let Some(i) = next {
        if s.kind(i) == Kind::OpenTag
            || s.is_keyword(next, b"return")
            || s.is_any_punct(next, &[b";", b"{", b"}", b"(", b"[", b",", b":"])
        {
            break;
        }
        if s.is_punct(next, b")") {
            return None;
        }
        start = if s.is_punct(next, b"]") {
            s.match_backward(i)?
        } else {
            i
        };
        next = s.prev_meaningful(start);
    }
    (s.kind(start) == Kind::Variable).then_some(start)
}

/// The end of "$a->b['c']" that starts at start.
fn chain_end(s: &Stream, start: usize) -> Option<usize> {
    if s.kind(start) != Kind::Variable {
        return None;
    }
    let mut end = start;
    while let Some(next) = s.next_meaningful(end) {
        if s.is_any_punct(Some(next), &[b"->", b"?->"]) {
            end = s
                .next_meaningful(next)
                .filter(|&member| matches!(s.kind(member), Kind::Ident | Kind::Variable))?;
        } else if s.is_punct(Some(next), b"[") {
            end = s.match_forward(next)?;
        } else {
            break;
        }
    }
    Some(end)
}

/// The end of the string with variables that starts at start.
fn string_end(s: &Stream, start: usize) -> Option<usize> {
    let mut depth = 0;
    (start..s.len()).find(|&i| {
        match s.at(i).part {
            Part::Head => depth += 1,
            Part::Tail => depth -= 1,
            _ => {}
        }
        depth == 0
    })
}
