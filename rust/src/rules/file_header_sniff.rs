use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::{DocPart, PhpcsFile, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_report::{CodingError, Report};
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

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        report_header(f, &mut report);
        report.into_errors()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    start: usize,
    end: usize,
}

impl Part {
    /// The name in the message of a wrong group and in the one of a wrong order.
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Part::Tag => ("tag", "opening PHP tag"),
            Part::DocComment => ("docblock", "file-level docblock"),
            Part::Declare => ("declare", "declare statements"),
            Part::Namespace => ("namespace", "namespace declaration"),
            Part::Use => ("use", "class-based use imports"),
            Part::UseFunction => ("use function", "function-based use imports"),
            Part::UseConst => ("use const", "constant-based use imports"),
        }
    }
}

fn report_header(f: &PhpcsFile, report: &mut Report) {
    let Some((is_first, statements)) = find_header(f) else {
        return;
    };
    let tag = statements.first().map_or(0, |tag| tag.start);
    let has_hashbang = || {
        let html = trim(f.content(tag - 1));
        let line = html.rsplit(|&c| c == b'\n').next().unwrap_or(html);
        f.kind(tag - 1) == Kind::InlineHtml && line.starts_with(b"#!")
    };
    if !is_first || tag > 0 && !has_hashbang() {
        let message = "The file header must be the first content in the file";
        report.add(tag, "HeaderPosition", message);
    }

    let mut found: Vec<&Statement> = Vec::new();
    for (n, statement) in statements.iter().enumerate() {
        if let Some(next) = statements.get(n + 1)
            && next.part != statement.part
            && let Some(first) = found.iter().find(|first| first.part == next.part)
        {
            let message = format!(
                "Similar statements must be grouped together inside header blocks; the first \"{}\" statement was found on line {}",
                next.part.names().0,
                f.line(first.start)
            );
            report.add(next.start, "IncorrectGrouping", message);
        }
        if !found.iter().any(|first| first.part == statement.part) {
            found.push(statement);
        }
    }
    for pair in found.windows(2) {
        let part = pair[1].part;
        if pair[0].part < part {
            continue;
        }
        let before = found.iter().map(|first| first.part).filter(|&p| p < part);
        let message = format!(
            "The {} must follow the {} in the file header",
            part.names().1,
            before.max().unwrap_or(Part::Tag).names().1
        );
        report.add(pair[1].start, "IncorrectOrder", message);
    }
}

fn space_header(f: &PhpcsFixer) {
    let statements = find_header(f).map_or(Vec::new(), |found| found.1);
    for (n, statement) in statements.iter().enumerate() {
        let next = statements.get(n + 1);
        if next.is_some_and(|next| next.part == statement.part) {
            clear_lines_after(f, statement.end);
        } else {
            one_blank_line_after(f, statement.end);
        }
    }
}

/// The header of the file, and if it starts with the first open tag.
fn find_header(f: &PhpcsFile) -> Option<(bool, Vec<Statement>)> {
    let is_tag = |i: usize| f.kind(i) == Kind::OpenTag && !f.orig(i).starts_with(b"<?=");
    let first = f.next(0, is_tag)?;
    let mut statements = header(f, first);
    if statements.is_empty() {
        return None;
    }
    let mut tag = first;
    // a file can start with HTML
    while statements.len() < 2 {
        let next = f.next(tag + 1, |i| is_tag(i) || declares_class(f, i));
        match next {
            Some(next) if declares_class(f, next) => break,
            Some(next) => {
                tag = next;
                statements = header(f, next);
            }
            None if tag == first && first == 0 => break,
            None => return None,
        }
    }
    Some((tag == first, statements))
}

/// The statements of the header that starts with the open tag.
fn header(f: &PhpcsFile, tag: usize) -> Vec<Statement> {
    let mut out = Vec::new();
    let mut next = f.next_non_space(tag + 1);
    if next.is_some() {
        out.push(Statement {
            part: Part::Tag,
            start: tag,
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
                    start: i,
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
        out.push(Statement {
            part,
            start: i,
            end,
        });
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
