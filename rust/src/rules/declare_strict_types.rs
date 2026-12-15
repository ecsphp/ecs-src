use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Starts the file with "declare(strict_types=1);".
pub struct DeclareStrictTypes;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let is_echo_tag = |i: usize| s.at(i).is(Kind::OpenTag, b"<?=");
        if !s.is_monolithic_php() || (0..s.len()).any(is_echo_tag) {
            return false;
        }
        let Some((name, value)) = strict_types(s) else {
            add_declaration(s);
            return true;
        };
        let changed = s.at(name).value != b"strict_types" || s.at(value).value != b"1";
        if changed {
            s.set_value(name, b"strict_types");
            s.set_value(value, b"1");
        }
        changed
    }
}

/// The name and the value in "declare(strict_types=1)".
fn strict_types(s: &Stream) -> Option<(usize, usize)> {
    let declares = (0..s.len()).filter(|&i| s.is_keyword(Some(i), b"declare"));
    let directives = declares.flat_map(|declare| {
        let open = s.next_meaningful(declare);
        let close = open.and_then(|open| s.match_forward(open));
        open.unwrap_or(0)..close.unwrap_or(0)
    });
    directives
        .filter(|&i| s.at(i).value.eq_ignore_ascii_case(b"strict_types"))
        .find_map(|name| {
            let equals = s.next_meaningful(name)?;
            let value = s.next_meaningful(equals)?;
            let is_set = s.is_punct(Some(equals), b"=") && s.kind(value) == Kind::Number;
            is_set.then_some((name, value))
        })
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
