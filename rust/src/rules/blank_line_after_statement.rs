use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::statements::{block_end, line_breaks, with_joined_space};
use crate::stream::Stream;
use crate::token::{Kind, Token};

const DEFAULT_STATEMENTS: &[&str] = &[
    "declare", "do", "for", "foreach", "if", "switch", "try", "while",
];

/// Puts a blank line after the configured statements, like between the "}" of
/// an "if" and the "return" on the next line.
#[derive(Clone)]
pub struct BlankLineAfterStatement {
    /// Of the default ones and "match".
    pub statements: Vec<String>,
}

impl Default for BlankLineAfterStatement {
    fn default() -> Self {
        Self {
            statements: DEFAULT_STATEMENTS.iter().map(|&n| n.into()).collect(),
        }
    }
}

impl Fixer for BlankLineAfterStatement {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\BlankLineAfterStatementFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/BlankLineAfterStatementFixer.php")
    }

    fn priority(&self) -> i32 {
        -21
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(statements) = options.get("statements").and_then(Value::as_strings) {
            f.statements = statements.into_iter().map(String::from).collect();
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        (0..s.len()).any(|i| self.is_configured(s, i))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let mut changed = false;
            for i in (1..s.len()).rev() {
                if !self.is_configured(s, i)
                    || s.is_keyword(Some(i), b"while") && s.do_of_while(i).is_some()
                    || s.is_keyword(Some(i), b"match") && !is_at_statement_start(s, i)
                {
                    continue;
                }
                let Some(end) = statement_end(s, i) else {
                    continue;
                };
                let Some(next) = s.next_meaningful(end) else {
                    continue;
                };
                if s.is_punct(Some(next), b"}") || s.kind(next) == Kind::CloseTag {
                    continue;
                }
                let end = skip_trailing_comment(s, end);
                changed |= ensure_blank_line_after(s, end);
            }
            changed
        })
    }
}

impl BlankLineAfterStatement {
    fn is_configured(&self, s: &Stream, i: usize) -> bool {
        s.kind(i) == Kind::Keyword
            && self
                .statements
                .iter()
                .any(|name| s.is_keyword(Some(i), name.as_bytes()))
    }
}

/// The last token of the statement at i, with its else, catch and finally parts.
/// None for the alternative syntax and when a closing tag ends the statement.
fn statement_end(s: &Stream, i: usize) -> Option<usize> {
    let mut body = s.next_meaningful(i)?;
    if s.is_punct(Some(body), b"(") {
        body = s.next_meaningful(s.match_forward(body)?)?;
    }
    if s.is_punct(Some(body), b":") || s.kind(body) == Kind::CloseTag {
        return None;
    }
    let end = if s.is_punct(Some(body), b";") {
        body
    } else if s.is_punct(Some(body), b"{") {
        s.match_forward(body)?
    } else {
        braceless_body_end(s, body)?
    };

    let semicolon_after = |i: usize| {
        s.next_meaningful(i)
            .filter(|&next| s.is_punct(Some(next), b";"))
    };
    if s.is_keyword(Some(i), b"match") {
        return semicolon_after(end);
    }
    if s.is_keyword(Some(i), b"do") {
        let condition = s.next_meaningful(s.next_meaningful(end)?)?;
        return semicolon_after(s.match_forward(condition)?);
    }

    let Some(next) = s.next_meaningful(end) else {
        return Some(end);
    };
    if s.is_keyword(Some(next), b"else") {
        let after = s.next_meaningful(next);
        let nested_if = after.filter(|_| s.is_keyword(after, b"if"));
        return statement_end(s, nested_if.unwrap_or(next));
    }
    if s.is_any_keyword(Some(next), &[b"elseif", b"catch", b"finally"]) {
        return statement_end(s, next);
    }
    Some(end)
}

/// The end of the body at i, which has no braces of its own.
fn braceless_body_end(s: &Stream, mut i: usize) -> Option<usize> {
    const NESTED: &[&[u8]] = &[
        b"declare", b"do", b"for", b"foreach", b"if", b"switch", b"try", b"while",
    ];
    if s.is_any_keyword(Some(i), NESTED) {
        return statement_end(s, i);
    }
    while i < s.len() && s.kind(i) != Kind::CloseTag {
        if s.is_punct(Some(i), b";") {
            return Some(i);
        }
        // a semicolon in the body of a closure does not end the statement
        i = block_end(s, i).unwrap_or(i) + 1;
    }
    None
}

/// The result of the "match" at i is not used.
fn is_at_statement_start(s: &Stream, i: usize) -> bool {
    s.prev_meaningful(i).is_some_and(|p| {
        s.is_any_punct(Some(p), &[b";", b"{", b"}"])
            || s.kind(p) == Kind::OpenTag && s.at(p).value != b"<?="
    })
}

/// The comment after the statement on the same line, or else its end.
fn skip_trailing_comment(s: &Stream, end: usize) -> usize {
    let has_comment = end + 2 < s.len()
        && s.kind(end + 1) == Kind::Whitespace
        && line_breaks(&s.at(end + 1).value) == 0
        && s.at(end + 2).is_comment();
    if has_comment { end + 2 } else { end }
}

fn ensure_blank_line_after(s: &mut Stream, i: usize) -> bool {
    let next = i + 1;
    if s.kind(next) != Kind::Whitespace {
        s.insert_at(next, Token::new(Kind::Whitespace, b"\n\n"));
        return true;
    }
    let v = &s.at(next).value;
    let v = match line_breaks(v) {
        0 => [b"\n\n", trim_blanks_start(v)].concat(),
        1 => [b"\n", v.as_slice()].concat(),
        _ => return false,
    };
    s.set_value(next, v);
    true
}

fn trim_blanks_start(v: &[u8]) -> &[u8] {
    let blanks = v.iter().take_while(|c| matches!(c, b' ' | b'\t')).count();
    &v[blanks..]
}
