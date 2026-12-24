use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::lexer::is_integer_literal;
use crate::option_values::config_int_or_text;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_sniff::index_of;
use crate::stream::Stream;
use crate::token::Kind;

/// Adds "declare(strict_types = 1);", with an empty line before and after it,
/// or the spaces and lines that are set.
#[derive(Clone, Copy)]
pub struct DeclareStrictTypesSniff {
    /// One space after the open tag in the place of the lines before.
    pub on_first_line: bool,
    pub lines_before: i64,
    pub lines_after: i64,
    pub spaces_around_equals: usize,
}

impl Default for DeclareStrictTypesSniff {
    fn default() -> Self {
        DeclareStrictTypesSniff {
            on_first_line: false,
            lines_before: 1,
            lines_after: 1,
            spaces_around_equals: 1,
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        let first_line = options.get("declareOnFirstLine").and_then(Value::as_bool);
        rule.on_first_line = first_line.unwrap_or(false);
        let count = |key: &str| {
            options
                .get(key)
                .map(|_| config_int_or_text(options, key, 1))
        };
        if let Some(lines) = count("linesCountBeforeDeclare") {
            rule.lines_before = lines;
        }
        if let Some(lines) = count("linesCountAfterDeclare") {
            rule.lines_after = lines;
        }
        if let Some(spaces) = count("spacesCountAroundEqualsSign") {
            rule.spaces_around_equals = spaces.max(0) as usize;
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let spaces = vec![b' '; self.spaces_around_equals];
        let declaration = [b"strict_types", &spaces[..], b"=", &spaces, b"1"].concat();
        fix_file(s, |f| self.process(f, &declaration))
    }
}

impl DeclareStrictTypesSniff {
    fn process(&self, f: &PhpcsFixer, declaration: &[u8]) {
        let is_open_tag = |i: usize| f.kind(i) == Kind::OpenTag && f.orig(i) != b"<?=";
        let Some(open) = f.find(0..f.len(), is_open_tag) else {
            return;
        };
        let Some(declare) = f.next_code(open).filter(|&i| f.is_keyword(i, b"declare")) else {
            add_declare(f, open, declaration);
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
            f.changeset(|| f.add_before(closer, &[b", ", declaration].concat()));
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
        if f.content_of(strict..number + 1) != declaration {
            f.changeset(|| f.change_range(strict..number + 1, declaration));
        }
        self.space_before(f, open, declare);
        if let Some(semicolon) = f.next_code(closer) {
            self.space_after(f, semicolon);
        }
    }

    fn space_before(&self, f: &PhpcsFixer, open: usize, declare: usize) {
        let Some(before) = f.prev_non_space(declare) else {
            return;
        };
        let mut space = f.content_of(before + 1..declare);
        if before == open && f.content(open).len() > 5 {
            space.splice(0..0, f.content(open)[5..].iter().copied());
        }
        if self.on_first_line {
            if space != b" " {
                f.changeset(|| f.change_range(open..declare, b"<?php "));
            }
            return;
        }
        let mut lines = self.lines_before + 1;
        if f.line(declare) != f.line(open) {
            let mut wanted = lines;
            // a line comment has its line break
            let text = f.content(before);
            if f.kind(before) == Kind::Comment
                && (text.starts_with(b"//") || text.starts_with(b"#"))
            {
                lines -= 1;
                wanted -= 1;
            }
            if count_lines(f, &space) as i64 == wanted {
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

    fn space_after(&self, f: &PhpcsFixer, semicolon: usize) {
        let Some(next) = f.next_non_space(semicolon + 1) else {
            return;
        };
        let breaks = count_lines(f, &f.content_of(semicolon + 1..next)) as i64;
        if (breaks - 1).max(0) == self.lines_after {
            return;
        }
        f.changeset(|| {
            f.remove(semicolon + 1..next);
            add_lines(f, semicolon, self.lines_after + 1);
        });
    }
}

fn add_declare(f: &PhpcsFixer, open: usize, declaration: &[u8]) {
    // PHP rejects the declaration after any output
    if open > 0 && !f.orig(0).starts_with(b"#!") {
        return;
    }
    let takes_space = !f.content(open).ends_with(f.eol)
        && open + 1 < f.len()
        && f.kind(open + 1) == Kind::Whitespace;
    let end = open + 1 + usize::from(takes_space);
    let text = [b"<?php declare(", declaration, b");", f.eol].concat();
    f.changeset(|| f.change_range(open..end, &text));
}

fn add_lines(f: &PhpcsFixer, i: usize, count: i64) {
    let text = [f.text(i), f.eol.repeat(count.max(0) as usize)].concat();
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
