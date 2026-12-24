use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Starts the file with "declare(strict_types=1);". The strategy
/// "add_when_missing" keeps the value of an existing declaration and "remove"
/// takes the declaration away.
#[derive(Clone, Copy, Default)]
pub struct DeclareStrictTypes {
    pub strategy: Strategy,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Strategy {
    #[default]
    Enforce,
    AddWhenMissing,
    Remove,
}

impl Fixer for DeclareStrictTypes {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Strict/DeclareStrictTypesFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(strategy) = options.get("strategy").and_then(Value::as_str) {
            // blink treats an unknown strategy like "add_when_missing"
            f.strategy = match strategy {
                "" | "enforce" => Strategy::Enforce,
                "remove" => Strategy::Remove,
                _ => Strategy::AddWhenMissing,
            };
        }
        let preserve = options
            .get("preserve_existing_declaration")
            .and_then(Value::as_bool);
        if preserve == Some(true) && f.strategy == Strategy::Enforce {
            f.strategy = Strategy::AddWhenMissing;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let is_echo_tag = |i: usize| s.at(i).is(Kind::OpenTag, b"<?=");
        if !s.is_monolithic_php() || (0..s.len()).any(is_echo_tag) {
            return false;
        }
        let declaration = declaration(s);
        if self.strategy == Strategy::Remove {
            let before = s.render();
            if let Some(declaration) = declaration {
                remove_declaration(s, &declaration);
                s.clear_empty_tokens();
            }
            return s.render() != before;
        }
        let Some(declaration) = declaration else {
            add_declaration(s);
            return true;
        };
        let [name, _, value] = declaration.sequence;
        let lower = s.at(name).value.to_ascii_lowercase();
        let mut changed = s.at(name).value != lower;
        s.set_value(name, lower);
        if self.strategy == Strategy::Enforce && s.at(value).value != b"1" {
            s.set_value(value, b"1");
            changed = true;
        }
        changed
    }
}

fn add_declaration(s: &mut Stream) {
    let tag = usize::from(s.kind(0) == Kind::InlineHtml);
    let mut declaration = b"<?php declare(strict_types=1);".to_vec();
    let has_space = tag + 1 < s.len() && s.kind(tag + 1) == Kind::Whitespace;
    let mut end = tag;
    let mut rest: &[u8] = b"";
    if has_space {
        // the first character belongs to the open tag
        let space = &s.at(tag + 1).value;
        rest = &space[if space.starts_with(b"\r\n") { 2 } else { 1 }..];
        end += 1;
    }
    if end + 1 < s.len() || !rest.is_empty() {
        declaration.push(b'\n');
        let blanks = rest.iter().take_while(|c| matches!(c, b' ' | b'\t'));
        declaration.extend_from_slice(&rest[blanks.count()..]);
    }
    let lexed = Stream::from_source(&declaration);
    s.replace_range(tag + 1, end, lexed.tokens()[1..].to_vec());
}

struct Declaration {
    declare: usize,
    open: usize,
    close: usize,
    /// "strict_types", "=" and the integer
    sequence: [usize; 3],
}

/// The first declare that holds "strict_types = <integer>".
fn declaration(s: &Stream) -> Option<Declaration> {
    let is_integer = |i: usize| {
        let v = s.at(i).value.to_ascii_lowercase();
        s.kind(i) == Kind::Number
            && (v.starts_with(b"0x") || !v.iter().any(|c| matches!(c, b'.' | b'e')))
    };
    (0..s.len())
        .filter(|&i| s.is_keyword(Some(i), b"declare"))
        .find_map(|declare| {
            let open = s.next_meaningful(declare)?;
            let close = s.match_forward(open)?;
            let sequence = (open..=close).find_map(|name| {
                let equals = s.next_meaningful(name)?;
                let value = s.next_meaningful(equals)?;
                let found = s.kind(name) == Kind::Ident
                    && s.at(name).value.eq_ignore_ascii_case(b"strict_types")
                    && s.is_punct(Some(equals), b"=")
                    && value <= close
                    && is_integer(value);
                found.then_some([name, equals, value])
            })?;
            Some(Declaration {
                declare,
                open,
                close,
                sequence,
            })
        })
}

fn remove_declaration(s: &mut Stream, d: &Declaration) {
    let [start, _, end] = d.sequence;
    let mut has_other = false;
    let mut i = s.next_meaningful(d.open);
    while let Some(j) = i.filter(|&j| j < d.close) {
        if s.kind(j) == Kind::Ident && !d.sequence.contains(&j) {
            has_other = true;
            break;
        }
        i = s.next_meaningful(j);
    }
    if !has_other {
        let Some(semicolon) = s.next_meaningful(d.close) else {
            return;
        };
        clear_range(s, d.declare, semicolon);
        return;
    }
    clear_range(s, start, end);
    if let Some(comma) = s
        .prev_meaningful(start)
        .filter(|&p| s.is_punct(Some(p), b","))
    {
        s.clear_and_merge_space(comma);
        if let Some(next) = s.next_meaningful(end) {
            remove_leading_blanks(s, next);
        }
    } else if let Some(comma) = s
        .next_meaningful(end)
        .filter(|&n| s.is_punct(Some(n), b","))
    {
        s.clear_and_merge_space(comma);
        if let Some(after) = s.next_meaningful(comma) {
            remove_leading_blanks(s, after);
        }
    }
}

fn clear_range(s: &mut Stream, from: usize, to: usize) {
    for i in (from..=to).rev() {
        if !s.at(i).value.is_empty() {
            s.clear_and_merge_space(i);
        }
    }
}

/// Tokens::removeLeadingWhitespace with " \t": drops the blanks before index.
fn remove_leading_blanks(s: &mut Stream, index: usize) {
    let Some(ws) = (0..index).rev().find(|&j| !s.at(j).value.is_empty()) else {
        return;
    };
    if s.kind(ws) != Kind::Whitespace {
        return;
    }
    let content = s.at(ws).value.to_vec();
    let mut keep = 0;
    let before = ws.checked_sub(1).map(|p| s.at(p));
    // a line comment owns the line break that ends it
    if before.is_some_and(|p| p.kind == Kind::Comment && !p.value.starts_with(b"/*")) {
        keep = match content.as_slice() {
            [b'\r', b'\n', ..] => 2,
            [b'\n' | b'\r', ..] => 1,
            _ => return,
        };
        if content.len() == keep {
            return;
        }
    }
    if content[keep..].iter().any(|c| !matches!(c, b' ' | b'\t')) {
        return;
    }
    if keep == 0 {
        s.clear(ws);
    } else {
        s.set_value(ws, &content[..keep]);
    }
}
