use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

const DEFAULT_STATEMENTS: &[&str] = &["break", "continue", "declare", "return", "throw", "try"];

/// Puts a blank line before the configured statements, by default break,
/// continue, declare, return, throw and try.
#[derive(Clone, Default)]
pub struct BlankLineBeforeStatement {
    /// None keeps the default statements.
    pub statements: Option<Vec<String>>,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(statements) = options.get("statements").and_then(Value::as_strings) {
            f.statements = Some(statements.into_iter().map(String::from).collect());
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let enabled = |name: &str| match &self.statements {
            Some(statements) => statements.iter().any(|s| s == name),
            None => DEFAULT_STATEMENTS.contains(&name),
        };
        let mut changed = false;
        let mut i = s.len();
        while i > 1 {
            i -= 1;
            let Some(name) = statement(s, i).filter(|name| enabled(name)) else {
                continue;
            };
            if name == "while" && is_while_of_do(s, i) || name == "case" && is_enum_case(s, i) {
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

/// The name in the statements option of the token at i.
fn statement(s: &Stream, i: usize) -> Option<&'static str> {
    let t = s.at(i);
    match t.kind {
        Kind::DocComment => return Some("phpdoc"),
        Kind::Ident => {
            let is_exit =
                t.value.eq_ignore_ascii_case(b"exit") || t.value.eq_ignore_ascii_case(b"die");
            let is_member = s.is_any_punct(s.prev_meaningful(i), &[b"->", b"?->", b"::"]);
            return (is_exit && !is_member).then_some("exit");
        }
        Kind::Keyword => {}
        _ => return None,
    }
    let lower = t.value.to_ascii_lowercase();
    const NAMES: &[&str] = &[
        "break",
        "case",
        "continue",
        "declare",
        "default",
        "do",
        "for",
        "foreach",
        "goto",
        "if",
        "include",
        "include_once",
        "require",
        "require_once",
        "return",
        "switch",
        "throw",
        "try",
        "while",
        "yield",
    ];
    if let Some(name) = NAMES.iter().find(|n| n.as_bytes() == lower.as_slice()) {
        return Some(name);
    }
    // the lexer makes one token of "yield from", as PHP does
    (lower.starts_with(b"yield") && lower.ends_with(b"from")).then_some("yield_from")
}

/// The "while" at i ends a "do" loop.
fn is_while_of_do(s: &Stream, i: usize) -> bool {
    let Some(end) = s.prev_meaningful(i).filter(|&e| s.is_punct(Some(e), b"}")) else {
        return false;
    };
    s.match_backward(end)
        .is_some_and(|start| s.is_keyword(s.prev_meaningful(start), b"do"))
}

/// The "case" at i is in an enum, not a switch.
fn is_enum_case(s: &Stream, i: usize) -> bool {
    let mut prev = i;
    loop {
        let Some(p) = (0..prev).rev().find(|&j| {
            s.is_punct(Some(j), b"}")
                || s.is_keyword(Some(j), b"enum")
                || s.is_keyword(Some(j), b"switch")
        }) else {
            return false;
        };
        if s.is_punct(Some(p), b"}") {
            match s.match_backward(p) {
                Some(open) => prev = open,
                None => return false,
            }
            continue;
        }
        return s.is_keyword(Some(p), b"enum");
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
        0 => {
            let kept = v.len()
                - v.iter()
                    .rev()
                    .take_while(|c| matches!(c, b' ' | b'\t'))
                    .count();
            [&v[..kept], b"\n\n"].concat()
        }
        1 => [b"\n", v.as_slice()].concat(),
        _ => return false,
    };
    s.set_value(i - 1, v);
    true
}
