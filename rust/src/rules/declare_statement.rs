use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::class_statements::line_before;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::{expand_tabs, line_end};
use crate::stream::Stream;
use crate::token::Kind;

/// Formats a declare: "DECLARE ( Strict_Types = 1 ) ;" to "declare(strict_types=1);", with the braces of a block on their own lines.
pub struct DeclareStatement;

impl Fixer for DeclareStatement {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\DeclareStatementSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Files/DeclareStatementSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.is_keyword(Some(i), b"declare") {
                changed |= fix_declare(s, i);
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn fix_declare(s: &mut Stream, declare: usize) -> bool {
    let mut changed = false;
    // each part follows the one before, with nothing but space between
    let Some(open) = next_punct(s, declare, b"(") else {
        return false;
    };
    let Some(directive) = s
        .next_meaningful(open)
        .filter(|&i| s.kind(i) == Kind::Ident)
    else {
        return false;
    };
    let Some(equals) = next_punct(s, directive, b"=") else {
        return false;
    };
    let Some(value) = s.next_meaningful(equals).filter(|&i| is_integer(s, i)) else {
        return false;
    };
    let Some(close) = s.match_forward(open) else {
        return false;
    };
    let after = s.next_non_whitespace(close);
    let has_lines = (close..after.unwrap_or(close)).any(|i| s.at(i).has_newline());
    if let Some(block) = s
        .next_meaningful(close)
        .filter(|&i| s.is_punct(Some(i), b"{"))
    {
        changed |= fix_block(s, declare, block);
        if after == Some(block) {
            changed |= set_space_after(s, close, b" ");
        }
    } else if s.is_punct(after, b";") {
        changed |= remove_space_after(s, close);
    } else if after.is_some_and(|i| s.kind(i) == Kind::CloseTag) && has_lines {
        changed |= set_space_after(s, close, b" ");
    }
    if s.next_non_whitespace(value) == Some(close) {
        changed |= remove_space_after(s, value);
    }
    changed |= remove_space_after(s, equals);
    changed |= remove_space_after(s, directive);
    if s.at(directive).value.iter().any(u8::is_ascii_uppercase) {
        let lower = s.at(directive).value.to_ascii_lowercase();
        s.set_value(directive, lower);
        changed = true;
    }
    changed |= remove_space_after(s, open);
    changed | remove_space_after(s, declare)
}

fn next_punct(s: &Stream, i: usize, v: &[u8]) -> Option<usize> {
    s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), v))
}

fn is_integer(s: &Stream, i: usize) -> bool {
    let v = s.at(i).value.to_ascii_lowercase();
    s.kind(i) == Kind::Number
        && (v.starts_with(b"0x") || !v.iter().any(|c| matches!(c, b'.' | b'e')))
}

/// Removes the space after the token at i, unless a comment follows.
fn remove_space_after(s: &mut Stream, i: usize) -> bool {
    let is_space = s.kind(i + 1) == Kind::Whitespace && !s.at(i + 2).is_comment();
    if is_space {
        s.remove_at(i + 1);
    }
    is_space
}

/// Puts the content of the braces on lines of its own.
fn fix_block(s: &mut Stream, declare: usize, open: usize) -> bool {
    let Some(close) = s.match_forward(open) else {
        return false;
    };
    let eol = line_end(s);
    let column = expand_tabs(&line_before(s, declare), 0).1;
    let mut changed = false;

    let space = if s.kind(close - 1) == Kind::Whitespace {
        s.at(close - 1).value.to_vec()
    } else {
        Vec::new()
    };
    let is_aligned = expand_tabs(&line_before(s, close), 0).1 == column;
    let indent = vec![b' '; column];
    let wanted = match space.iter().rposition(|&c| c == b'\n') {
        None => [&space[..0], eol, if is_aligned { &space } else { &indent }].concat(),
        Some(_) if is_aligned => space.clone(),
        Some(p) if p + 1 < space.len() => [&space[..=p], &indent].concat(),
        // PHP_CodeSniffer writes the indent over the last line break
        Some(p) => {
            let start = if space[..p].ends_with(b"\r") {
                p - 1
            } else {
                p
            };
            let rest = &space[..start];
            if rest.contains(&b'\n') {
                [rest, &indent].concat()
            } else {
                [rest, eol, &indent].concat()
            }
        }
    };
    if wanted != space {
        changed |= set_space_after(
            s,
            if space.is_empty() {
                close - 1
            } else {
                close - 2
            },
            &wanted,
        );
    }

    let Some(next) = s.next_meaningful(open) else {
        return changed;
    };
    if (open..next).all(|i| !s.at(i).has_newline()) {
        let before = s.prev_non_whitespace(next).unwrap_or(open);
        changed |= set_space_after(s, before, eol);
    }
    changed
}
