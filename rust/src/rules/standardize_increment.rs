use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Rewrites "$i += 1" to "++$i" and "$i -= 1" to "--$i".
pub struct StandardizeIncrement;

impl Fixer for StandardizeIncrement {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\StandardizeIncrementFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/StandardizeIncrementFixer.php")
    }

    fn priority(&self) -> i32 {
        16
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if let Some((start, end, one)) = increment_by_one(s, i) {
                let operator = if s.at(i).value == b"+=" { b"++" } else { b"--" };
                s.replace_range(i, one, Vec::new());
                if s.is_inline_space(end + 1) {
                    s.remove_at(end + 1);
                }
                s.insert_at(start, Token::new(Kind::Punct, operator));
                changed = true;
                i = start;
            }
            i += 1;
        }
        changed
    }
}

/// Start and end of the target, and the "1", when the operator at i adds or
/// subtracts one.
fn increment_by_one(s: &Stream, i: usize) -> Option<(usize, usize, usize)> {
    if !s.is_punct(Some(i), b"+=") && !s.is_punct(Some(i), b"-=") {
        return None;
    }
    let end = s.prev_meaningful(i)?;
    let start = target_start(s, end).filter(|&start| target_end(s, start) == Some(end))?;
    let one = s
        .next_meaningful(i)
        .filter(|&n| s.at(n).is(Kind::Number, b"1"))?;
    let after = s.next_meaningful(one).map(|n| s.at(n))?;
    let ends = after.kind == Kind::Punct
        && matches!(after.value.as_slice(), b";" | b")" | b"]" | b"," | b":");
    (ends && !s.has_comment(start, one)).then_some((start, end, one))
}

/// The variable that the target ending at end starts with, like "$a" of
/// "$a->b[$c]".
fn target_start(s: &Stream, end: usize) -> Option<usize> {
    let mut start = end;
    let mut k = end + 1;
    while k > 0 {
        k -= 1;
        let t = s.at(k);
        if t.is_trivia() {
            continue;
        }
        if t.kind == Kind::OpenTag || s.is_keyword(Some(k), b"return") {
            break;
        }
        if t.kind == Kind::Punct {
            match t.value.as_slice() {
                b"]" => k = s.match_backward(k)?,
                b";" | b"{" | b"}" | b"(" | b")" | b"[" | b"," | b":" => break,
                _ => {}
            }
        }
        start = k;
    }
    (s.kind(start) == Kind::Variable).then_some(start)
}

/// The last token of the "->" and "[...]" chain that starts at start.
fn target_end(s: &Stream, start: usize) -> Option<usize> {
    let mut end = start;
    while let Some(next) = s.next_meaningful(end) {
        if s.is_punct(Some(next), b"->") || s.is_punct(Some(next), b"?->") {
            end = s
                .next_meaningful(next)
                .filter(|&n| matches!(s.kind(n), Kind::Ident | Kind::Variable))?;
        } else if s.is_punct(Some(next), b"[") {
            end = s.match_forward(next)?;
        } else {
            break;
        }
    }
    Some(end)
}
