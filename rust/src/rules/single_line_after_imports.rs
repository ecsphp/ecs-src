use super::blank_line_between_import_groups::{Import, namespace_imports};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Ensures one blank line after the last import of a block.
pub struct SingleLineAfterImports;

impl Fixer for SingleLineAfterImports {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Import\SingleLineAfterImportsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Import/SingleLineAfterImportsFixer.php")
    }

    fn priority(&self) -> i32 {
        -11
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let imports: Vec<Import> = namespace_imports(s).concat();
        for import in imports.iter().rev() {
            changed |= fix_after(s, import);
        }
        changed
    }
}

fn fix_after(s: &mut Stream, import: &Import) -> bool {
    let indent = indent_before(s, import.start).to_vec();
    let mut changed = false;
    let mut end = import.end;
    if s.kind(end) == Kind::CloseTag {
        end -= usize::from(s.kind(end - 1) == Kind::Whitespace);
        s.insert_at(end, Token::new(Kind::Punct, b";"));
        changed = true;
    }
    let mut at = end + 1;
    if at == s.len() {
        s.insert_at(
            at,
            Token::new(Kind::Whitespace, [b"\n\n", &indent[..]].concat()),
        );
        return true;
    }
    if s.is_inline_space(at) && s.tokens().get(at + 1).is_some_and(Token::is_comment) {
        at += 1;
    }
    if s.at(at).is_comment() {
        at += 1;
    }
    let is_before_import = s.is_keyword(s.next_meaningful(end), b"use");
    let breaks: &[u8] = if is_before_import { b"\n" } else { b"\n\n" };
    if at == s.len() || s.kind(at) != Kind::Whitespace {
        s.insert_at(at, Token::new(Kind::Whitespace, [breaks, &indent].concat()));
        return true;
    }
    let v = &s.at(at).value;
    let count = v.iter().filter(|&&c| c == b'\n').count();
    let want = [breaks, &indent].concat();
    if count == 2 || (is_before_import && count > 0) || *v == want[..] {
        return changed;
    }
    s.set_value(at, want);
    true
}

fn indent_before(s: &Stream, i: usize) -> &[u8] {
    if i == 0 || s.kind(i - 1) != Kind::Whitespace {
        return b"";
    }
    let mut v = s.at(i - 1).value.as_slice();
    if i > 1 && s.kind(i - 2) == Kind::OpenTag {
        // PHP lexes the first blank or line break as part of "<?php"
        v = v.strip_prefix(b"\r\n").unwrap_or(&v[1..]);
    }
    match v.iter().rposition(|&c| c == b'\n') {
        Some(br) => &v[br + 1..],
        None if i > 1 && s.kind(i - 2) == Kind::Comment => v,
        None => b"",
    }
}
