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
        for i in (1..s.len()).rev() {
            if !ends_expression(s, i) {
                continue;
            }
            let Some((start, end, one)) = increment_by_one(s, i) else {
                continue;
            };
            let is_plus = (end..one).any(|j| s.is_punct(Some(j), b"+="));
            for j in end + 1..=one {
                let t = s.at(j);
                let is_line_break = t.kind == Kind::Whitespace
                    && t.value.iter().all(|c| matches!(c, b'\n' | b'\r'));
                if !t.is_comment() && !is_line_break {
                    s.clear(j);
                }
            }
            s.insert_at(
                start,
                Token::new(Kind::Punct, if is_plus { b"++" } else { b"--" }),
            );
            changed = true;
        }
        if changed {
            s.clear_empty_tokens();
        }
        changed
    }
}

fn ends_expression(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::CloseTag
        || s.is_any_punct(Some(i), &[b";", b")", b"]", b",", b":"])
        || (s.is_punct(Some(i), b"}")
            && s.match_backward(i)
                .is_some_and(|open| !s.is_block_open(open) && !s.opens_property_hooks(open, false)))
}

/// Start and end of the target, and the "1", when "+= 1" or "-= 1" stands
/// before the token at i.
fn increment_by_one(s: &Stream, i: usize) -> Option<(usize, usize, usize)> {
    let one = s
        .prev_meaningful(i)
        .filter(|&one| s.at(one).is(Kind::Number, b"1"))?;
    let operator = s
        .prev_meaningful(one)
        .filter(|&operator| s.is_any_punct(Some(operator), &[b"+=", b"-="]))?;
    Some((
        target_start(s, operator)?,
        s.prev_meaningful(operator)?,
        one,
    ))
}

/// AbstractIncrementOperatorFixer::findStart: where the target before the
/// operator at i starts.
fn target_start(s: &Stream, i: usize) -> Option<usize> {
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
    if s.at(prev).is(Kind::Variable, b"$") {
        return target_start(s, index);
    }
    if s.is_any_punct(Some(prev), &[b"->", b"?->"]) {
        return target_start(s, prev);
    }
    if !s.is_punct(Some(prev), b"::") {
        return Some(index);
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
    Some(start)
}
