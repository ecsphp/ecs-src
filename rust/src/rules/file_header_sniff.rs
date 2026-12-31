use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts a blank line between the parts of the file header (doc comment, declares,
/// namespace, imports) and removes those inside of a part.
pub struct FileHeaderSniff;

impl Fixer for FileHeaderSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\FileHeaderSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Files/FileHeaderSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, space_header)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Tag,
    DocComment,
    Declare,
    Namespace,
    Use,
    UseFunction,
    UseConst,
}

struct Statement {
    part: Part,
    end: usize,
}

fn space_header(f: &PhpcsFixer) {
    let is_tag = |i: usize| f.kind(i) == Kind::OpenTag && !f.orig(i).starts_with(b"<?=");
    let Some(first) = f.next(0, is_tag) else {
        return;
    };
    let statements = header(f, first);
    if statements.is_empty() {
        return;
    }
    let mut tag = first;
    let mut found = Some(statements);
    // a file can start with HTML
    while found.as_ref().is_some_and(|found| found.len() < 2) {
        let next = f.next(tag + 1, |i| is_tag(i) || declares_class(f, i));
        match next {
            Some(next) if declares_class(f, next) => break,
            Some(next) => {
                tag = next;
                found = Some(header(f, next));
            }
            None if tag == first && first == 0 => break,
            None => found = None,
        }
    }
    for (n, statement) in found.iter().flatten().enumerate() {
        let next = found.iter().flatten().nth(n + 1);
        if next.is_some_and(|next| next.part == statement.part) {
            clear_lines_after(f, statement.end);
        } else {
            one_blank_line_after(f, statement.end);
        }
    }
}

/// The statements of the header that starts with the open tag.
fn header(f: &PhpcsFile, tag: usize) -> Vec<Statement> {
    let mut out = Vec::new();
    let mut next = f.next_non_space(tag + 1);
    if next.is_some() {
        out.push(Statement {
            part: Part::Tag,
            end: tag,
        });
    }
    while let Some(i) = next {
        let part = if f.doc(i) == Some(DocPart::Open) {
            if out.iter().any(|s| s.part == Part::DocComment) {
                break;
            }
            let close = f.next(i, |j| f.doc(j) == Some(DocPart::Close));
            let end = close.unwrap_or(f.len() - 1);
            let is_var = |j: usize| {
                f.doc(j) == Some(DocPart::Tag) && f.content(j).eq_ignore_ascii_case(b"@var")
            };
            if documents_file(f, end) && !(i..end).any(is_var) {
                out.push(Statement {
                    part: Part::DocComment,
                    end,
                });
            }
            next = f.next_non_space(end + 1);
            continue;
        } else if f.is_any_keyword(i, &[b"declare", b"namespace"]) {
            if has_body(f, i) {
                break;
            }
            if f.is_keyword(i, b"declare") {
                Part::Declare
            } else {
                Part::Namespace
            }
        } else if f.is_use(i) {
            let kind = f.next_effective(i + 1);
            match kind
                .map(|kind| f.content(kind).to_ascii_lowercase())
                .as_deref()
            {
                Some(b"function") => Part::UseFunction,
                Some(b"const") => Part::UseConst,
                _ => Part::Use,
            }
        } else if matches!(f.kind(i), Kind::Comment | Kind::DocComment) {
            next = f.next_non_space(i + 1);
            continue;
        } else {
            break;
        };
        let end = f.scopes().end_of_statement(f, i);
        out.push(Statement { part, end });
        next = f.next_non_space(end + 1);
    }
    out
}

/// The doc comment that ends there is not the one of a class or function.
fn documents_file(f: &PhpcsFile, end: usize) -> bool {
    let mut next = f.next_effective(end + 1);
    while let Some(close) = next
        .filter(|&i| f.kind(i) == Kind::AttributeStart)
        .and_then(|i| f.closer(i))
    {
        next = f.next_effective(close + 1);
    }
    !f.is_any_keyword(
        next,
        &[
            b"class",
            b"interface",
            b"trait",
            b"enum",
            b"function",
            b"switch",
            b"case",
            b"default",
            b"else",
            b"elseif",
            b"catch",
            b"finally",
            b"match",
            b"private",
            b"public",
            b"protected",
            b"abstract",
            b"static",
            b"final",
            b"readonly",
        ],
    )
}

/// The declare or namespace holds its code in braces.
fn has_body(f: &PhpcsFile, i: usize) -> bool {
    let mut j = i + 1;
    while j < f.len() && !f.is(j, b";") && f.kind(j) != Kind::CloseTag {
        if f.is(j, b"{") || (f.is(j, b":") && f.is_keyword(i, b"declare")) {
            return true;
        }
        if f.is(j, b"(") {
            j = f.closer(j).unwrap_or(j);
        }
        j += 1;
    }
    false
}

fn declares_class(f: &PhpcsFile, i: usize) -> bool {
    if f.is_keyword(i, b"enum") {
        let next = f.next_effective(i + 1);
        return next.is_some_and(|next| f.kind(next) == Kind::Ident);
    }
    f.is_class_like(i) && !f.is_member_access(f.prev_effective(i))
}

fn one_blank_line_after(f: &PhpcsFixer, end: usize) {
    let Some(next) = f.next_non_space(end + 1) else {
        return;
    };
    match f.line(next) - f.line(end) {
        0 => f.prepend(next, &f.eol.repeat(2)),
        1 => f.append(end, f.eol),
        2 => {}
        _ => f.changeset(|| {
            for i in (end + 1..next).take_while(|&i| f.line(i) != f.line(end) + 2) {
                f.clear(i);
            }
        }),
    }
}

fn clear_lines_after(f: &PhpcsFixer, end: usize) {
    let next = f.next_non_space(end + 1).unwrap_or(0);
    if f.line(next) <= f.line(end) + 1 {
        return;
    }
    f.changeset(|| {
        for i in (end + 1..next).filter(|&i| f.line(i) != f.line(end)) {
            if f.line(i) == f.line(next) {
                break;
            }
            f.clear(i);
        }
    });
}
