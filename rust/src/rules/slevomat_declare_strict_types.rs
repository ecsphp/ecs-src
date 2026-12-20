use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::lexer::is_integer_literal;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_sniff::index_of;
use crate::stream::Stream;
use crate::token::Kind;

const DECLARATION: &[u8] = b"strict_types = 1";

/// Adds "declare(strict_types = 1);", with an empty line before and after it.
pub struct DeclareStrictTypesSniff;

impl Fixer for DeclareStrictTypesSniff {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/DeclareStrictTypesSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// Strict types turn type juggling into errors.
    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, process)
    }
}

fn process(f: &PhpcsFixer) {
    let is_open_tag = |i: usize| f.kind(i) == Kind::OpenTag && f.orig(i) != b"<?=";
    let Some(open) = f.find(0..f.len(), is_open_tag) else {
        return;
    };
    let Some(declare) = f.next_code(open).filter(|&i| f.is_keyword(i, b"declare")) else {
        add_declare(f, open);
        return;
    };
    let Some(parenthesis) = f.next_code(declare).filter(|&i| f.is(i, b"(")) else {
        return;
    };
    let Some(closer) = f.partner(parenthesis) else {
        return;
    };
    let is_strict = |i: usize| f.kind(i) == Kind::Ident && f.content(i) == b"strict_types";
    let Some(strict) = f.find(parenthesis + 1..closer, is_strict) else {
        f.changeset(|| f.add_before(closer, &[b", ", DECLARATION].concat()));
        return;
    };
    let is_number = |i: usize| f.kind(i) == Kind::Number && is_integer_literal(f.orig(i));
    let Some(number) = f.find(strict + 1..f.len(), is_number) else {
        return;
    };
    if f.content(number) != b"1" {
        f.changeset(|| f.replace_tabs(number, b"1"));
        return;
    }
    if f.content_of(strict..number + 1) != DECLARATION {
        f.changeset(|| f.change_range(strict..number + 1, DECLARATION));
    }
    space_before(f, open, declare);
    if let Some(semicolon) = f.next_code(closer) {
        space_after(f, semicolon);
    }
}

fn add_declare(f: &PhpcsFixer, open: usize) {
    // PHP rejects the declaration after any output
    if open > 0 && !f.orig(0).starts_with(b"#!") {
        return;
    }
    let takes_space = !f.content(open).ends_with(f.eol)
        && open + 1 < f.len()
        && f.kind(open + 1) == Kind::Whitespace;
    let end = open + 1 + usize::from(takes_space);
    let text = [b"<?php declare(", DECLARATION, b");", f.eol].concat();
    f.changeset(|| f.change_range(open..end, &text));
}

fn space_before(f: &PhpcsFixer, open: usize, declare: usize) {
    let Some(before) = f.prev_non_space(declare) else {
        return;
    };
    let mut lines = 2;
    if f.line(declare) != f.line(open) {
        let mut space = f.content_of(before + 1..declare);
        if before == open && f.content(open).len() > 5 {
            space.splice(0..0, f.content(open)[5..].iter().copied());
        }
        // a line comment has its line break
        let text = f.content(before);
        if f.kind(before) == Kind::Comment && (text.starts_with(b"//") || text.starts_with(b"#")) {
            lines = 1;
        }
        if count_lines(f, &space) == lines {
            return;
        }
    }
    f.changeset(|| {
        if before == open {
            f.replace_tabs(open, b"<?php");
        }
        f.remove(before + 1..declare);
        add_lines(f, before, lines);
    });
}

fn space_after(f: &PhpcsFixer, semicolon: usize) {
    let Some(next) = f.next_non_space(semicolon + 1) else {
        return;
    };
    if count_lines(f, &f.content_of(semicolon + 1..next)) == 2 {
        return;
    }
    f.changeset(|| {
        f.remove(semicolon + 1..next);
        add_lines(f, semicolon, 2);
    });
}

fn add_lines(f: &PhpcsFixer, i: usize, count: usize) {
    let text = [f.text(i), f.eol.repeat(count)].concat();
    f.replace(i, text);
}

fn count_lines(f: &PhpcsFile, mut v: &[u8]) -> usize {
    let mut count = 0;
    while let Some(at) = index_of(v, f.eol) {
        v = &v[at + f.eol.len()..];
        count += 1;
    }
    count
}
