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
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            let Some((value, mut end)) = isset_ternary(s, i) else {
                continue;
            };
            let mut tokens = value;
            tokens.push(Token::new(Kind::Whitespace, b" "));
            tokens.push(Token::new(Kind::Punct, b"??"));
            tokens.push(Token::new(Kind::Whitespace, b" "));
            if s.kind(end + 1) == Kind::Whitespace {
                end += 1;
            }
            s.replace_range(i, end, tokens);
            changed = true;
        }
        changed
    }
}

/// The checked value and the ":" of "isset($a) ? $a :" at i.
fn isset_ternary(s: &Stream, i: usize) -> Option<(Vec<Token>, usize)> {
    if !s.is_keyword(Some(i), b"isset")
        || s.prev_meaningful(i).is_some_and(|p| binds_tighter(s.at(p)))
    {
        return None;
    }
    let open = s
        .next_meaningful(i)
        .filter(|&n| s.is_punct(Some(n), b"("))?;
    let close = s.match_forward(open)?;
    let question = s
        .next_meaningful(close)
        .filter(|&n| s.is_punct(Some(n), b"?"))?;
    let colon = ternary_colon(s, question)?;
    s.next_meaningful(colon)?;
    if s.has_comment(i, colon) || has_comma(s, open, close) {
        return None;
    }
    let checked = significant(s, open, close);
    let is_same = checked.len() == significant(s, question, colon).len()
        && checked
            .iter()
            .zip(significant(s, question, colon))
            .all(|(a, b)| a.kind == b.kind && a.value == b.value);
    if checked.is_empty() || !is_same {
        return None;
    }
    let first = s.next_non_whitespace(open)?;
    let last = s.prev_non_whitespace(close)?;
    Some((s.tokens()[first..=last].to_vec(), colon))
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

/// The ":" of the ternary whose "?" is at question.
fn ternary_colon(s: &Stream, question: usize) -> Option<usize> {
    let (mut depth, mut nested) = (0, 0);
    for j in question + 1..s.len() {
        let t = s.at(j);
        if t.kind != Kind::Punct {
            continue;
        }
        match t.value.as_slice() {
            b"(" | b"[" | b"{" => depth += 1,
            b")" | b"]" | b"}" if depth == 0 => return None,
            b")" | b"]" | b"}" => depth -= 1,
            _ if depth > 0 => {}
            b"?" => nested += 1,
            b":" if nested == 0 => return Some(j),
            b":" => nested -= 1,
            b";" => return None,
            _ => {}
        }
    }
    None
}

/// "isset($a, $b)" cannot be converted.
fn has_comma(s: &Stream, open: usize, close: usize) -> bool {
    let mut depth = 0;
    for j in open + 1..close {
        let t = s.at(j);
        if t.kind != Kind::Punct {
            continue;
        }
        match t.value.as_slice() {
            b"(" | b"[" | b"{" => depth += 1,
            b")" | b"]" | b"}" => depth -= 1,
            b"," if depth == 0 => return true,
            _ => {}
        }
    }
    false
}
