use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Rewrites "isset($a) ? $a : $b" to "$a ?? $b".
pub struct TernaryToNullCoalescing;

impl Fixer for TernaryToNullCoalescing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\TernaryToNullCoalescingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/TernaryToNullCoalescingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            let Some((first, colon)) = isset_ternary(s, i) else {
                continue;
            };
            s.set_value(colon, b"??");
            // comments stay, each with the space after it
            let kept: Vec<Token> = (i..first)
                .filter(|&j| {
                    s.at(j).is_comment()
                        || (j > i && s.kind(j) == Kind::Whitespace && s.at(j - 1).is_comment())
                })
                .map(|j| s.at(j).clone())
                .collect();
            s.replace_range(i, first - 1, kept);
            changed = true;
        }
        changed
    }
}

/// The value after the "?" and the ":" of "isset($a) ? $a : ..." at i.
fn isset_ternary(s: &Stream, i: usize) -> Option<(usize, usize)> {
    if !s.is_keyword(Some(i), b"isset") {
        return None;
    }
    if let Some(prev) = s.prev_meaningful(i) {
        let is_cast = s
            .match_backward(prev)
            .is_some_and(|open| s.is_punct(Some(prev), b")") && s.is_cast_paren(open));
        if is_cast || binds_tighter(s.at(prev)) {
            return None;
        }
    }
    let open = s
        .next_meaningful(i)
        .filter(|&n| s.is_punct(Some(n), b"("))?;
    let close = s.match_forward(open)?;
    let question = s
        .next_meaningful(close)
        .filter(|&n| s.is_punct(Some(n), b"?"))?;
    let colon = s.next_punct(question, &[b":"])?;
    let checked = significant(s, open, close);
    // "$this ?? $a" does not compile
    let is_this = checked.len() == 1 && checked[0].value == b"$this";
    let is_changing = checked.iter().any(|t| {
        t.is(Kind::Punct, b"(")
            || t.is(Kind::Punct, b"++")
            || t.is(Kind::Punct, b"--")
            || (t.kind == Kind::Keyword && t.value.to_ascii_lowercase().starts_with(b"yield"))
    });
    let value = significant(s, question, colon);
    let is_same = checked.len() == value.len()
        && checked
            .iter()
            .zip(value)
            .all(|(a, b)| a.kind == b.kind && a.value == b.value);
    if checked.is_empty() || is_this || is_changing || !is_same {
        return None;
    }
    Some((s.next_meaningful(question)?, colon))
}

fn significant(s: &Stream, open: usize, close: usize) -> Vec<&Token> {
    s.tokens()[open + 1..close]
        .iter()
        .filter(|t| !t.is_trivia())
        .collect()
}

/// The operator before isset() takes its result before the ternary does.
pub(super) fn binds_tighter(t: &Token) -> bool {
    t.kind == Kind::Punct
        && matches!(
            t.value.as_slice(),
            b"&&"
                | b"||"
                | b"??"
                | b"--"
                | b"++"
                | b"=="
                | b">="
                | b"==="
                | b"!="
                | b"<>"
                | b"!=="
                | b"<="
                | b"**"
                | b"<<"
                | b">>"
                | b"<=>"
                | b"!"
                | b"%"
                | b"&"
                | b"*"
                | b"+"
                | b"-"
                | b"/"
                | b":"
                | b"^"
                | b"|"
                | b"~"
                | b"."
        )
}
