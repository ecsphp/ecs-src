use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Splits a list or group import, one per line: "use A\{B, C};" -> "use A\B;"
/// and "use A\C;". Without group_to_single_imports the groups stay.
#[derive(Clone, Copy)]
pub struct SingleImportPerStatement {
    pub group_to_single_imports: bool,
}

impl Default for SingleImportPerStatement {
    fn default() -> Self {
        SingleImportPerStatement {
            group_to_single_imports: true,
        }
    }
}

impl Fixer for SingleImportPerStatement {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Import\SingleImportPerStatementFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Import/SingleImportPerStatementFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        let option = options.get("group_to_single_imports");
        if let Some(v) = option.and_then(Value::as_bool) {
            f.group_to_single_imports = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if s.is_keyword(Some(i), b"use") && !s.in_class_like_body(i) {
                changed |= split_list(s, i) || (self.group_to_single_imports && split_group(s, i));
            }
        }
        changed
    }
}

/// Splits "use A, B;" at i. A group, a closure use and a trait adaptation stay.
pub(super) fn split_list(s: &mut Stream, i: usize) -> bool {
    let Some((modifier, start)) = modifier_and_start(s, i) else {
        return false;
    };
    let Some(end) = (start..s.len())
        .find(|&k| s.is_punct(Some(k), b"{") || s.is_punct(Some(k), b";"))
        .filter(|&k| s.is_punct(Some(k), b";"))
    else {
        return false;
    };
    let names: Vec<_> = s.tokens()[start..end]
        .split(|t| t.is(Kind::Punct, b","))
        .map(|name| (modifier.clone(), trim(name).to_vec()))
        .collect();
    if names.len() < 2 {
        return false;
    }
    replace(s, i, end, names);
    true
}

/// Splits "use A\{B, function c};" at i.
fn split_group(s: &mut Stream, i: usize) -> bool {
    let Some((outer, start)) = modifier_and_start(s, i) else {
        return false;
    };
    let Some(open) = (start..s.len())
        .find(|&k| s.is_punct(Some(k), b"{") || s.is_punct(Some(k), b";"))
        .filter(|&k| s.is_punct(Some(k), b"{"))
    else {
        return false;
    };
    let Some(close) = s.match_forward(open) else {
        return false;
    };
    let Some(end) = s
        .next_meaningful(close)
        .filter(|&n| s.is_punct(Some(n), b";"))
    else {
        return false;
    };
    // "use A\// comment" would not parse; blink leaves that to its lint step
    if s.has_comment(i, end) {
        return false;
    }
    let prefix = trim(&s.tokens()[start..open]);
    let mut names = Vec::new();
    for item in s.tokens()[open + 1..close].split(|t| t.is(Kind::Punct, b",")) {
        let mut item = trim(item);
        let mut modifier = outer.clone();
        // a trailing comma leaves an empty item
        let Some(first) = item.first() else {
            continue;
        };
        if is_modifier(first) {
            modifier = Some(first.clone());
            item = trim(&item[1..]);
        }
        names.push((modifier, [prefix, item].concat()));
    }
    if names.is_empty() {
        return false;
    }
    replace(s, i, end, names);
    true
}

fn is_modifier(t: &Token) -> bool {
    t.kind == Kind::Keyword
        && (t.value.eq_ignore_ascii_case(b"function") || t.value.eq_ignore_ascii_case(b"const"))
}

/// The "function" or "const" of the use at i and where its names start; None
/// for a closure use.
fn modifier_and_start(s: &Stream, i: usize) -> Option<(Option<Token>, usize)> {
    let mut start = s.next_non_whitespace(i)?;
    let modifier = Some(s.at(start).clone()).filter(is_modifier);
    if modifier.is_some() {
        start = s.next_non_whitespace(start)?;
    }
    (!s.is_punct(Some(start), b"(")).then_some((modifier, start))
}

pub(super) fn trim(mut tokens: &[Token]) -> &[Token] {
    while let [first, rest @ ..] = tokens
        && first.kind == Kind::Whitespace
    {
        tokens = rest;
    }
    while let [rest @ .., last] = tokens
        && last.kind == Kind::Whitespace
    {
        tokens = rest;
    }
    tokens
}

/// Replaces the statement i..=end with one use per name.
fn replace(s: &mut Stream, i: usize, end: usize, names: Vec<(Option<Token>, Vec<Token>)>) {
    let mut line_break = b"\n".to_vec();
    if i > 0 && s.kind(i - 1) == Kind::Whitespace {
        let v = &s.at(i - 1).value;
        if let Some(last) = v.iter().rposition(|&c| c == b'\n') {
            line_break = v[last..].to_vec();
        }
    }
    let space = || Token::new(Kind::Whitespace, b" ");
    let mut out = Vec::new();
    for (modifier, name) in names {
        if !out.is_empty() {
            out.push(Token::new(Kind::Whitespace, line_break.clone()));
        }
        out.extend([Token::new(Kind::Keyword, b"use"), space()]);
        if let Some(modifier) = modifier {
            out.extend([modifier, space()]);
        }
        out.extend(name);
        out.push(Token::new(Kind::Punct, b";"));
    }
    s.replace_range(i, end, out);
}
