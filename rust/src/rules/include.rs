use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token, split_binary_prefix};

/// Puts a single space between include/require and its argument. Like blink, it
/// keeps parentheses around the argument.
pub struct Include;

impl Fixer for Include {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\IncludeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/IncludeFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if is_include(s, i) {
                changed |= fix_include(s, i);
            }
        }
        if changed {
            s.clear_empty_tokens();
        }
        changed
    }
}

fn fix_include(s: &mut Stream, i: usize) -> bool {
    let mut changed = false;
    let end = (i..s.len()).find(|&j| s.is_punct(Some(j), b";") || s.kind(j) == Kind::CloseTag);
    if let Some(end) = end.filter(|&end| s.kind(end) != Kind::CloseTag) {
        let is_comment_after = s
            .next_non_whitespace(end)
            .is_some_and(|n| s.at(n).is_comment());
        changed |= !is_comment_after && clear_space(s, end - 1);
    }
    let parentheses = s
        .next_meaningful(i)
        .filter(|&open| s.is_punct(Some(open), b"("))
        .and_then(|open| Some((open, s.match_forward(open)?)));
    if let Some((open, close)) = parentheses {
        let next = s.next_meaningful(close);
        let is_statement =
            s.is_punct(next, b";") || next.is_some_and(|n| s.kind(n) == Kind::CloseTag);
        // "foo(require('a.php'))" does not need its own ones either
        let is_wrapped = s
            .prev_meaningful(i)
            .is_some_and(|prev| next.is_some() && s.match_forward(prev) == next);
        if !is_statement && !is_wrapped {
            return changed;
        }
        for at in [open, close] {
            let is_comment = |j: Option<usize>| j.is_some_and(|j| s.at(j).is_comment());
            let before = !is_comment(s.next_non_whitespace(at));
            let after = !is_comment(s.prev_non_whitespace(at));
            if before {
                clear_space(s, at - 1);
            }
            if after {
                clear_space(s, at + 1);
            }
        }
        s.clear_and_merge_space(open);
        s.clear_and_merge_space(close);
        changed = true;
    }
    let Some(next) = (i + 1..s.len()).find(|&j| !s.at(j).value.is_empty()) else {
        return changed;
    };
    let t = s.at(next);
    let needs_space = t.kind == Kind::Whitespace
        || parentheses.is_some()
        || matches!(t.kind, Kind::Variable | Kind::Comment)
        || is_plain_string(t);
    needs_space && s.ensure_blank_at(next) || changed
}

/// Removes the space at i, but not the line break that ends a "//" comment.
fn clear_space(s: &mut Stream, i: usize) -> bool {
    if i >= s.len() || s.kind(i) != Kind::Whitespace || s.at(i).value.is_empty() {
        return false;
    }
    if i > 0 && s.at(i - 1).is_line_comment() {
        let v = &s.at(i).value;
        let len = if v.starts_with(b"\r\n") { 2 } else { 1 };
        if v.len() <= len {
            return false;
        }
        let line_break = v[..len].to_vec();
        s.set_value(i, line_break);
        return true;
    }
    s.clear(i);
    true
}

fn is_include(s: &Stream, i: usize) -> bool {
    [
        &b"include"[..],
        b"include_once",
        b"require",
        b"require_once",
    ]
    .iter()
    .any(|word| s.is_keyword(Some(i), word))
        && !s
            .prev_meaningful(i)
            .is_some_and(|p| matches!(s.at(p).value.as_slice(), b"->" | b"?->" | b"::"))
}

/// A quoted string without an unescaped "$".
pub(super) fn is_plain_string(t: &Token) -> bool {
    if !t.is_literal() || t.starts_heredoc() || t.is_shell_exec() {
        return false;
    }
    let (_, v) = split_binary_prefix(&t.value);
    if !v.starts_with(b"\"") {
        return true;
    }
    let mut escaped = false;
    !v.iter().any(|&c| {
        let found = c == b'$' && !escaped;
        escaped = c == b'\\' && !escaped;
        found
    })
}
