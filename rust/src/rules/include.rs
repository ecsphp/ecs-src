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
        for i in 0.. {
            if i + 1 >= s.len() {
                break;
            }
            if !is_include(s, i) {
                continue;
            }
            let next = s.at(i + 1);
            if next.kind == Kind::Whitespace {
                let Some(argument) = s.next_meaningful(i) else {
                    continue;
                };
                if !next.has_newline() && next.value != b" " && !s.is_punct(Some(argument), b"(") {
                    s.set_value(i + 1, b" ");
                    changed = true;
                }
            } else if next.kind == Kind::Variable
                || next.is(Kind::Punct, b"\\")
                || is_plain_string(next)
            {
                s.insert_at(i + 1, Token::new(Kind::Whitespace, b" "));
                changed = true;
            }
        }
        changed
    }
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
fn is_plain_string(t: &Token) -> bool {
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
