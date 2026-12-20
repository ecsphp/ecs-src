use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts a blank line before break, continue, declare, return, throw and try.
pub struct BlankLineBeforeStatement;

impl Fixer for BlankLineBeforeStatement {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\BlankLineBeforeStatementFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/BlankLineBeforeStatementFixer.php")
    }

    fn priority(&self) -> i32 {
        -21
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = s.len();
        while i > 1 {
            i -= 1;
            if !s.is_any_keyword(
                Some(i),
                &[
                    b"break",
                    b"continue",
                    b"declare",
                    b"return",
                    b"throw",
                    b"try",
                ],
            ) {
                continue;
            }
            let start = with_comments(s, i);
            let Some(prev) = s.prev_non_whitespace(start) else {
                break;
            };
            if follows_statement(s, prev) {
                changed |= ensure_blank_line(s, start);
            }
            i = prev;
        }
        changed
    }
}

fn line_breaks(v: &[u8]) -> usize {
    v.iter().filter(|&&c| c == b'\n').count()
}

/// Where the comments on the lines right before the statement at i start.
fn with_comments(s: &Stream, mut i: usize) -> usize {
    while i > 0 {
        let has_blank_line =
            s.kind(i - 1) == Kind::Whitespace && line_breaks(&s.at(i - 1).value) > 1;
        let comment = s
            .prev_non_whitespace(i)
            .filter(|&p| p > 0 && s.at(p).is_comment());
        let Some(comment) = comment.filter(|&p| {
            !has_blank_line
                && s.kind(p - 1) == Kind::Whitespace
                && line_breaks(&s.at(p - 1).value) == 1
        }) else {
            break;
        };
        i = comment;
    }
    i
}

fn follows_statement(s: &Stream, prev: usize) -> bool {
    let mut p = prev;
    // a comment at the end of the line of a statement
    while s.at(p).is_trivia() {
        if p == 0 || s.at(p - 1).value.contains(&b'\n') {
            return false;
        }
        p -= 1;
    }
    s.is_any_punct(Some(p), &[b";", b"}"])
}

fn ensure_blank_line(s: &mut Stream, i: usize) -> bool {
    if s.kind(i - 1) != Kind::Whitespace {
        s.insert_at(i, Token::new(Kind::Whitespace, b"\n\n"));
        return true;
    }
    let v = &s.at(i - 1).value;
    let v = match line_breaks(v) {
        0 => b"\n\n".to_vec(),
        1 => [b"\n", v.as_slice()].concat(),
        _ => return false,
    };
    s.set_value(i - 1, v);
    true
}
