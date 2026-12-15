use crate::calls::{arguments, ident, punct, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Assigns null instead of unsetting a property.
pub struct NoUnsetOnProperty;

impl Fixer for NoUnsetOnProperty {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\NoUnsetOnPropertyFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/NoUnsetOnPropertyFixer.php")
    }

    fn priority(&self) -> i32 {
        25
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"unset") {
                continue;
            }
            // not the cast "(unset)"
            let call = s
                .next_meaningful(i)
                .filter(|&open| s.is_punct(Some(open), b"("))
                .and_then(|open| Some((open, s.match_forward(open)?)));
            let Some((open, close)) = call else {
                continue;
            };
            let variables: Vec<(usize, usize)> = arguments(s, open, close)
                .iter()
                .filter_map(|&(start, end)| {
                    Some((s.next_meaningful(start - 1)?, s.prev_meaningful(end + 1)?))
                })
                .collect();
            let is_property = |&(start, end): &(usize, usize)| is_property(s, start, end);
            // "if ($a) unset($a->b, $a->c);" would get statements out of the if
            let is_body = s.is_punct(s.prev_meaningful(i), b")")
                || s.is_any_keyword(s.prev_meaningful(i), &[b"else", b"do"]);
            if !variables.iter().any(is_property) || (is_body && variables.len() > 1) {
                continue;
            }
            for (k, variable) in variables.iter().enumerate().rev() {
                let is_last = k + 1 == variables.len();
                split_off(s, (i, open), *variable, k == 0, is_last);
            }
            changed = true;
        }
        s.clear_empty_tokens();
        changed
    }
}

/// Makes the variable a statement of its own; call is "unset" and its "(".
fn split_off(
    s: &mut Stream,
    call: (usize, usize),
    (start, end): (usize, usize),
    is_first: bool,
    is_last: bool,
) {
    let is_property = is_property(s, start, end);
    if is_last
        && is_property
        && let Some(close) = s.next_punct(end, &[b")"])
    {
        if let Some(comma) = s
            .prev_meaningful(close)
            .filter(|&p| s.is_punct(Some(p), b","))
        {
            s.clear_and_merge_space(comma);
        }
        s.clear_and_merge_space(close);
    }
    if !is_last && let Some(comma) = s.next_punct(end, &[b","]) {
        s.set_value(comma, b";");
    }
    if is_property {
        s.insert_slice_at(end + 1, vec![space(), punct(b"="), space(), ident(b"null")]);
    } else if !is_last {
        s.insert_at(end + 1, punct(b")"));
    }
    if is_first && is_property {
        s.clear_and_merge_space(call.1);
        s.clear_and_merge_space(call.0);
    } else if !is_first && !is_property {
        let unset = Token::new(Kind::Keyword, b"unset");
        s.insert_slice_at(start, vec![unset, punct(b"(")]);
    }
}

/// "$a->b" or "A::$b"
fn is_property(s: &Stream, start: usize, end: usize) -> bool {
    let t = s.at(start);
    let name = if t.kind == Kind::Variable && t.value != b"$" {
        s.next_meaningful(start)
            .filter(|&n| s.is_punct(Some(n), b"->"))
            .and_then(|operator| s.next_meaningful(operator))
            .filter(|&n| s.kind(n) == Kind::Ident)
    } else if t.kind == Kind::Ident || s.is_punct(Some(start), b"\\") {
        (start + 1..s.len())
            .find(|&i| {
                let t = s.at(i);
                !t.is_trivia() && t.kind != Kind::Ident && !s.is_any_punct(Some(i), &[b"::", b"\\"])
            })
            .filter(|&n| s.kind(n) == Kind::Variable && s.at(n).value != b"$")
    } else {
        None
    };
    name.is_some_and(|name| s.next_meaningful(name).is_none_or(|next| next >= end))
}
