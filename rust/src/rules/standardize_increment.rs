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
    let (start, variable) = target_start(s, i)?;
    if target_end(s, variable) != Some(end) {
        return None;
    }
    let one = s
        .next_meaningful(i)
        .filter(|&n| s.at(n).is(Kind::Number, b"1"))?;
    let after = s.next_meaningful(one).map(|n| s.at(n))?;
    let ends = after.kind == Kind::Punct
        && matches!(after.value.as_slice(), b";" | b")" | b"]" | b"," | b":");
    (ends && !s.has_comment(start, one)).then_some((start, end, one))
}

/// AbstractIncrementOperatorFixer::findStart: where the target before the
/// operator at i starts, and the variable that starts its chain, like "$a" of
/// "$a->b[$c]" or of "Foo::$a->b".
fn target_start(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let mut index = i;
    loop {
        index = s.prev_meaningful(index)?;
        if s.is_any_punct(Some(index), &[b")", b"]", b"}"]) {
            index = s.match_backward(index)?;
        }
        if s.kind(index) == Kind::Variable {
            break;
        }
    }
    let prev = s.prev_meaningful(index)?;
    if s.at(prev).is(Kind::Variable, b"$") || s.is_any_punct(Some(prev), &[b"->", b"?->"]) {
        return target_start(s, prev);
    }
    if !s.is_punct(Some(prev), b"::") {
        return Some((index, index));
    }
    let class = s.prev_meaningful(prev)?;
    if s.kind(class) != Kind::Ident && !s.is_keyword(Some(class), b"static") {
        return target_start(s, prev);
    }
    // "static::$a", "Foo\Bar::$a"
    let mut start = prev;
    while start > 0
        && (s.kind(start - 1) == Kind::Ident
            || s.is_keyword(Some(start - 1), b"static")
            || s.is_punct(Some(start - 1), b"\\"))
    {
        start -= 1;
    }
    Some((start, index))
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
