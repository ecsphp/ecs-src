use super::include::is_plain_string;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes redundant semicolons outside parentheses: "$a = 1;;" -> "$a = 1;".
pub struct NoEmptyStatement;

impl Fixer for NoEmptyStatement {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Semicolon\NoEmptyStatementFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Semicolon/NoEmptyStatementFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_any_keyword(Some(i), &[b"break", b"continue"]) {
                let Some(level) = s.next_meaningful(i) else {
                    break;
                };
                if s.at(level).is(Kind::Number, b"1") {
                    s.clear_and_merge_space(level);
                    changed = true;
                }
                i = level;
            } else if s.is_keyword(Some(i), b"for") {
                // "for ($i = 1; ; ++$i)"
                i = s
                    .next_meaningful(i)
                    .and_then(|open| s.match_forward(open))
                    .unwrap_or(i);
            } else if s.is_punct(Some(i), b";") {
                changed |= fix_semicolon(s, i);
            }
            i += 1;
        }
        if changed {
            s.clear_empty_tokens();
        }
        changed
    }
}

fn fix_semicolon(s: &mut Stream, i: usize) -> bool {
    let Some(prev) = s.prev_meaningful(i) else {
        return false;
    };
    let is_redundant = if s.is_punct(Some(prev), b"}") {
        s.match_backward(prev)
            .is_some_and(|open| s.is_block_open(open) && ends_statement(s, open))
    } else {
        s.is_punct(Some(prev), b";") || s.is_block_open(prev) || is_php_tag(s, prev)
    };
    if is_redundant {
        s.clear_and_merge_space(i);
        return true;
    }
    if !is_noop(s, i, prev) {
        return false;
    }
    s.clear_and_merge_space(i);
    s.clear_and_merge_space(prev);
    true
}

fn is_php_tag(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::OpenTag && s.at(i).value != b"<?="
}

/// Only a value stands before the ";" at i: "1;"
fn is_noop(s: &Stream, i: usize, value: usize) -> bool {
    let t = s.at(value);
    let is_value = match t.kind {
        Kind::Number | Kind::Variable => true,
        Kind::Ident => ![&b"exit"[..], b"die", b"eval"]
            .iter()
            .any(|word| t.value.eq_ignore_ascii_case(word)),
        _ => is_plain_string(t),
    };
    if !is_value {
        return false;
    }
    let ends_hooks = s.next_meaningful(i).is_some_and(|close| {
        s.is_punct(Some(close), b"}")
            && s.match_backward(close)
                .is_some_and(|open| s.opens_property_hooks(open, false))
    });
    !ends_hooks
        && s.prev_meaningful(value).is_some_and(|before| {
            s.is_punct(Some(before), b";")
                || s.is_block_open(before)
                || is_php_tag(s, before)
                || (s.is_punct(Some(before), b"}")
                    && s.match_backward(before)
                        .is_some_and(|open| s.is_block_open(open)))
        })
}

/// The block opened at open is a statement on its own, that needs no ";".
fn ends_statement(s: &Stream, open: usize) -> bool {
    let Some(before) = s.prev_meaningful(open) else {
        return false;
    };
    if is_php_tag(s, before)
        || s.is_any_keyword(Some(before), &[b"else", b"finally", b"namespace"])
        || s.is_any_punct(Some(before), &[b";", b"{", b"}"])
    {
        return true;
    }
    if s.kind(before) == Kind::Ident {
        let mut owner = s.prev_meaningful(before);
        while let Some(i) = owner.filter(|&i| {
            s.kind(i) == Kind::Ident
                || s.is_any_punct(Some(i), &[b",", b"\\"])
                || s.is_any_keyword(Some(i), &[b"extends", b"implements"])
        }) {
            owner = s.prev_meaningful(i);
        }
        return owner.is_some_and(|i| {
            s.is_keyword(Some(i), b"namespace") || (s.is_class_like(i) && !s.is_anonymous_class(i))
        });
    }
    if !s.is_punct(Some(before), b")") {
        return false;
    }
    let Some(owner) = s
        .match_backward(before)
        .and_then(|open| s.prev_meaningful(open))
    else {
        return false;
    };
    let controls: [&[u8]; 8] = [
        b"if", b"elseif", b"for", b"foreach", b"while", b"switch", b"catch", b"declare",
    ];
    s.is_any_keyword(Some(owner), &controls)
        || (s.kind(owner) == Kind::Ident && s.is_keyword(s.prev_meaningful(owner), b"function"))
}
