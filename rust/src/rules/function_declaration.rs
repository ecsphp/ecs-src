use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Normalizes the spaces and trailing comma of a function declaration.
pub struct FunctionDeclaration;

impl Fixer for FunctionDeclaration {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\FunctionDeclarationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/FunctionDeclarationFixer.php")
    }

    fn priority(&self) -> i32 {
        31
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if s.is_keyword(Some(i), b"function") {
                changed |= fix_function(s, i);
            } else if s.is_keyword(Some(i), b"fn") {
                changed |= fix_arrow_function(s, i);
            }
        }
        changed
    }
}

fn fix_arrow_function(s: &mut Stream, i: usize) -> bool {
    let mut open = s.next_non_whitespace(i);
    if let Some(reference) = open.filter(|_| s.is_punct(open, b"&")) {
        open = s.next_non_whitespace(reference);
    }
    let Some(open) = open.filter(|_| s.is_punct(open, b"(")) else {
        return false;
    };
    let changed = fix_parentheses(s, i, open);
    ensure_space(s, i + 1, i + 1) || changed
}

/// Fixes from the end, so the indexes before stay valid.
fn fix_function(s: &mut Stream, i: usize) -> bool {
    let mut open = i + 1;
    while open < s.len()
        && (matches!(s.kind(open), Kind::Whitespace | Kind::Ident) || s.is_punct(Some(open), b"&"))
    {
        open += 1;
    }
    if open >= s.len() || !s.is_punct(Some(open), b"(") {
        return false;
    }
    let parts: Vec<usize> = (i + 1..open)
        .filter(|&j| s.kind(j) != Kind::Whitespace)
        .collect();
    let reference = parts
        .first()
        .copied()
        .filter(|&j| s.is_punct(Some(j), b"&"));
    let name = parts.get(usize::from(reference.is_some())).copied();
    let is_known = parts.len() == usize::from(reference.is_some()) + usize::from(name.is_some())
        && name.is_none_or(|name| s.kind(name) == Kind::Ident);

    let mut changed = false;
    if is_known && name.is_none() {
        changed |= fix_closure_use(s, i, open);
    }
    changed |= fix_parentheses(s, i, open);
    if !is_known {
        return changed;
    }
    if let Some(name) = name {
        changed |= remove_space(s, name + 1);
        if let Some(reference) = reference {
            changed |= remove_space(s, reference + 1);
        }
    }
    changed |= ensure_space(s, i + 1, i + 1);
    if name.is_none()
        && i > 0
        && s.kind(i - 1) == Kind::Whitespace
        && s.is_keyword(s.prev_non_whitespace(i), b"static")
    {
        changed |= ensure_space(s, i - 1, i);
    }
    changed
}

/// Spaces around the "use" of the closure with parameters at open.
fn fix_closure_use(s: &mut Stream, function: usize, open: usize) -> bool {
    let after = s
        .match_forward(open)
        .and_then(|close| s.next_non_whitespace(close));
    let Some(keyword) = after.filter(|_| s.is_keyword(after, b"use")) else {
        return false;
    };
    let mut changed = false;
    if let Some(open) = s
        .next_non_whitespace(keyword)
        .filter(|&n| s.is_punct(Some(n), b"("))
    {
        changed |= fix_parentheses(s, function, open);
    }
    changed |= ensure_space(s, keyword + 1, keyword + 1);
    ensure_space(s, keyword - 1, keyword) || changed
}

/// Removes the space inside the parentheses, and the trailing comma when the
/// declaration up to them is on one line.
fn fix_parentheses(s: &mut Stream, function: usize, open: usize) -> bool {
    let Some(close) = s.match_forward(open) else {
        return false;
    };
    let mut changed = false;
    let comma = s
        .prev_meaningful(close)
        .filter(|&p| p > open && s.is_punct(Some(p), b","));
    let is_single_line = !s.tokens()[function..=close]
        .iter()
        .any(|t| t.value.contains(&b'\n'));
    let mut close = close;
    if let Some(comma) = comma.filter(|_| is_single_line) {
        let count = s.len();
        s.remove_and_merge_space(comma);
        close -= count - s.len();
        changed = true;
    }
    if close > open + 1 && remove_space(s, close - 1) {
        changed = true;
    }
    remove_space(s, open + 1) || changed
}

fn remove_space(s: &mut Stream, i: usize) -> bool {
    let is_space = s.is_inline_space(i);
    if is_space {
        s.remove_at(i);
    }
    is_space
}

/// Makes the whitespace at i one space, or inserts one at insert_at. A line break stays.
fn ensure_space(s: &mut Stream, i: usize, insert_at: usize) -> bool {
    if i >= s.len() {
        return false;
    }
    if s.kind(i) != Kind::Whitespace {
        s.insert_at(insert_at, Token::new(Kind::Whitespace, b" "));
        return true;
    }
    if s.at(i).has_newline() || s.at(i).value == b" " {
        return false;
    }
    s.set_value(i, b" ");
    true
}
