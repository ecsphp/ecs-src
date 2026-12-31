use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::line_end;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts each statement on its own line: "$a = 1; $b = 2;" gets a line break.
pub struct DisallowMultipleStatementsSniff;

/// The last ";" since the open tag.
struct Semicolon {
    at: usize,
    line: usize,
    in_for: bool,
}

impl Fixer for DisallowMultipleStatementsSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\DisallowMultipleStatementsSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Formatting/DisallowMultipleStatementsSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut prev: Option<Semicolon> = None;
        let mut ignored = false;
        let mut line = 1;
        // for each open "(", whether it belongs to a "for"
        let mut parens = Vec::new();
        let mut breaks = Vec::new();
        for (i, t) in s.tokens().iter().enumerate() {
            if t.kind == Kind::OpenTag {
                prev = None;
                ignored = false;
            } else if t.kind == Kind::Comment && is_phpcs_ignore(&t.value) {
                ignored = true;
            } else if t.is(Kind::Punct, b"(") {
                parens.push(s.is_keyword(s.prev_meaningful(i), b"for"));
            } else if t.is(Kind::Punct, b")") {
                parens.pop();
            } else if t.is(Kind::Punct, b";") {
                let in_for = parens.contains(&true);
                if let Some(prev) = prev
                    && prev.line == line
                    && !ignored
                    && !in_for
                    && !prev.in_for
                {
                    breaks.push(prev.at);
                }
                prev = Some(Semicolon {
                    at: i,
                    line,
                    in_for,
                });
                ignored = false;
            }
            line += t.value.iter().filter(|&&c| c == b'\n').count();
        }
        let eol = line_end(s);
        for &at in breaks.iter().rev() {
            let newline = Token::new(Kind::Whitespace, eol);
            if s.kind(at + 1) == Kind::Whitespace {
                s.set(at + 1, newline);
            } else {
                s.insert_at(at + 1, newline);
            }
        }
        !breaks.is_empty()
    }
}

/// The comment holds a "phpcs:ignore", after which the sniff fixes nothing.
fn is_phpcs_ignore(comment: &[u8]) -> bool {
    comment.split(|&c| c == b'\n').any(|line| {
        let start = line
            .iter()
            .position(|c| !b" \t/*#".contains(c))
            .unwrap_or(line.len());
        let text = line[start..].to_ascii_lowercase();
        let text = text.strip_prefix(b"@").unwrap_or(&text);
        text.starts_with(b"phpcs:ignore") && !text.starts_with(b"phpcs:ignorefile")
    })
}
