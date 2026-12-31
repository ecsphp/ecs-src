use std::path::Path;

use crate::array_items::{set_space_after, set_space_before};
use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{after_last_break, class_body_open, line_breaks, through_first_break};
use crate::phpcs::{column, line_end};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Place, Report, place, text};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Lays out trait imports: the first right after the "{" of the class, one trait
/// per "use", a blank line after the last and one conflict rule per line.
pub struct TraitUseDeclaration;

impl Fixer for TraitUseDeclaration {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Traits\UseDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Traits/UseDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if let Some(open) = class_body_open(s, i)
                && next_member(s, open + 1).1
            {
                changed |= fix_class(s, open);
                i = s.match_forward(open).unwrap_or(open);
            }
            i += 1;
        }
        if changed {
            relex(s);
        }
        changed
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        let mut i = 0;
        while i < f.len() {
            if f.is_use(i)
                && let Place::Class(class) = place(f, i)
                && let Some(close) = f.scopes().scopes[class].closer
            {
                report_class(f, class, i, &mut report);
                i = close;
            }
            i += 1;
        }
        report.into_errors()
    }
}

/// The next "use" in the class body and true, or the end of the body.
fn next_member(s: &Stream, from: usize) -> (usize, bool) {
    let mut i = from;
    while i < s.len() {
        if s.is_keyword(Some(i), b"use") {
            return (i, true);
        }
        if s.is_punct(Some(i), b"}") {
            return (i, false);
        }
        if s.is_any_punct(Some(i), &[b"{", b"(", b"["]) {
            i = s.match_forward(i).unwrap_or(i);
        }
        i += 1;
    }
    (s.len() - 1, false)
}

fn fix_class(s: &mut Stream, open: usize) -> bool {
    let mut changed = false;
    let mut import = next_member(s, open + 1).0;
    if s.prev_meaningful(import) == Some(open) {
        for i in open + 1..import {
            changed |= s.kind(i) == Kind::Whitespace && drop_blank_lines(s, i);
        }
    }
    let line_start = [line_end(s), &vec![b' '; column(s, import)]].concat();
    let mut is_split = false;
    let mut is_broken = false;
    loop {
        if !is_split {
            let end = s.next_punct(import, &[b";", b"{"]).unwrap_or(import);
            let close = s.match_forward(end).unwrap_or(end);
            is_broken = s.tokens()[import..close].iter().any(Token::has_newline);
        }
        is_split = false;
        changed |= set_space_after(s, import, b" ");
        let Some(mut end) = s.next_punct(import, &[b";", b"{"]) else {
            return changed;
        };
        if s.is_punct(Some(end), b"{") {
            changed |= fix_rules(s, import, end);
            let brace = s.next_punct(import, &[b"{"]);
            let Some(close) = brace.and_then(|brace| s.match_forward(brace)) else {
                return changed;
            };
            end = close;
        } else if let Some(comma) = s.next_punct(import, &[b","]).filter(|&comma| comma < end) {
            split_at(s, import, comma);
            changed = true;
            is_split = true;
            end = comma;
        }
        let (next, is_import) = next_member(s, end + 1);
        if !is_import {
            return changed | fix_space_after(s, is_broken, end, next);
        }
        import = next;
        let shares_line = !s.tokens()[end + 1..next].iter().any(Token::has_newline);
        if shares_line && s.prev_non_whitespace(next) == Some(end) {
            set_space_before(s, next, &line_start);
            import = end + 2;
            changed = true;
        }
    }
}

/// "use A, B;" -> "use A;" and "use B;" on the next line.
fn split_at(s: &mut Stream, import: usize, comma: usize) {
    let line_start = [line_end(s), &vec![b' '; column(s, import)]].concat();
    s.set_value(comma, b";");
    set_space_after(s, comma, b" ");
    s.insert_slice_at(
        comma + 1,
        vec![
            Token::new(Kind::Whitespace, line_start),
            Token::new(Kind::Keyword, b"use"),
        ],
    );
}

/// No blank line between the last import and the end of the class, at least one
/// before another member.
fn fix_space_after(s: &mut Stream, is_broken: bool, end: usize, class_close: usize) -> bool {
    if s.next_non_whitespace(end) == Some(class_close) {
        return s.kind(end + 1) == Kind::Whitespace && drop_blank_lines(s, end + 1);
    }
    let mut next = end + 1;
    while s.at(next).is_trivia() && !s.at(next).has_newline() {
        next += 1;
    }
    let eol = line_end(s);
    let v = &s.at(next).value;
    if s.kind(next) == Kind::Whitespace {
        let first = through_first_break(v);
        let with_blank_line = [first, eol, &v[first.len()..]].concat();
        let is_missing = line_breaks(v) == 1;
        if is_missing {
            s.set_value(next, with_blank_line);
        }
        return is_missing;
    }
    // a comment that goes on on the next line
    if s.at(next).is_trivia() {
        return false;
    }
    let at = if is_broken { end + 1 } else { next };
    s.insert_at(at, Token::new(Kind::Whitespace, eol.repeat(2)));
    true
}

fn drop_blank_lines(s: &mut Stream, i: usize) -> bool {
    let v = &s.at(i).value;
    let one = [through_first_break(v), after_last_break(v)].concat();
    let changed = line_breaks(v) > 1;
    if changed {
        s.set_value(i, one);
    }
    changed
}

/// "use A, B { ... }"
fn fix_rules(s: &mut Stream, import: usize, open: usize) -> bool {
    let Some(close) = s.match_forward(open) else {
        return false;
    };
    let mut changed = false;
    // from the end, so that the indexes stay valid
    if let Some(last) = s.prev_meaningful(close).filter(|&last| last > open) {
        changed |= one_line_break(s, last, close);
    }
    for i in (open + 1..close).rev() {
        if s.is_any_keyword(Some(i), &[b"insteadof", b"as"]) {
            let (before, after) = (!s.at(i - 1).is_comment(), !s.at(i + 1).is_comment());
            if !after || s.next_non_whitespace(i) == s.next_meaningful(i) {
                changed |= set_space_after(s, i, b" ");
            }
            if !before || s.prev_non_whitespace(i) == s.prev_meaningful(i) {
                changed |= set_space_before(s, i, b" ");
            }
        } else if s.is_punct(Some(i), b";") {
            let next = s.next_non_whitespace(i).unwrap_or(close);
            if next != close
                && !s.at(next).is_comment()
                && !s.tokens()[i..next].iter().any(Token::has_newline)
            {
                let eol = line_end(s);
                changed |= set_space_after(s, i, eol);
            }
            changed |= drop_space_before(s, i);
        }
    }
    if let Some(first) = s.next_meaningful(open).filter(|&first| first < close) {
        changed |= one_line_break(s, open, first);
    }
    changed | fix_names(s, import, open)
}

/// The names between "use" and the "{" go on one line.
fn fix_names(s: &mut Stream, import: usize, open: usize) -> bool {
    let mut changed = false;
    let names = import + 1..open;
    let is_broken = |t: &Token| t.is_line_comment() || t.is_comment() && t.has_newline();
    if !s.tokens()[names.clone()].iter().any(is_broken) {
        for i in names.clone() {
            let breaks = line_breaks(&s.at(i).value);
            if s.kind(i) == Kind::Whitespace && breaks > 0 {
                let v = [&vec![b' '; breaks], after_last_break(&s.at(i).value)].concat();
                s.set_value(i, v);
                changed = true;
            }
        }
    }
    let after_comment = s.at(open - 1).has_newline() && s.at(open - 2).is_line_comment();
    if after_comment {
        let v = [through_first_break(&s.at(open - 1).value), b" "].concat();
        changed |= set_space_before(s, open, &v);
    } else {
        changed |= set_space_before(s, open, b" ");
    }
    for i in names.rev() {
        if s.is_punct(Some(i), b",") {
            changed |= set_space_after(s, i, b" ") | drop_space_before(s, i);
        }
    }
    changed
}

fn drop_space_before(s: &mut Stream, i: usize) -> bool {
    let is_space = s.is_phpcs_space(i - 1);
    if is_space {
        s.drop_phpcs_space(i - 1);
    }
    is_space
}

/// The token at to starts the line after the one of from, unless a comment is in
/// between.
fn one_line_break(s: &mut Stream, from: usize, to: usize) -> bool {
    if s.next_non_whitespace(from) != Some(to) {
        return false;
    }
    let space = match s.kind(from + 1) {
        Kind::Whitespace => &s.at(from + 1).value[..],
        _ => b"",
    };
    if line_breaks(space) == 1 {
        return false;
    }
    let v = [line_end(s), after_last_break(space)].concat();
    set_space_after(s, from, &v)
}

/// Reports what a comment or another member keeps in place.
fn report_class(f: &PhpcsFile, class: usize, first: usize, report: &mut Report) {
    let scopes = &f.scopes().scopes;
    let (Some(open), Some(close)) = (scopes[class].opener, scopes[class].closer) else {
        return;
    };
    let mut imports = Vec::new();
    let mut i = first;
    while i < close {
        if f.is_use(i) {
            imports.push(i);
        }
        i = scopes[i].closer.unwrap_or(i) + 1;
    }

    if f.line(first_line(f, open, first)) != f.line(open) + 1
        && f.prev_effective(first)
            .is_some_and(|prev| f.line(prev) != f.line(open))
    {
        let kind = text(f, class).to_lowercase();
        let message = format!(
            "The first trait import statement must be declared on the first non-comment line after the {kind} opening brace"
        );
        report.add(first, "UseAfterBrace", message);
    }
    for (n, &import) in imports.iter().enumerate() {
        let before = f.prev_effective(import);
        if n > 0
            && before != f.prev_non_space(import)
            && before.is_some_and(|before| f.line(before) == f.line(import))
        {
            let message = "Each imported trait must be on its own line";
            report.add(import, "SpacingBeforeImport", message);
        }
        let end = if let (Some(open), Some(close)) = (scopes[import].opener, scopes[import].closer)
        {
            report_rules(f, import, (open, close), report);
            close
        } else if let Some(end) = f.next(import + 1, |i| f.is(i, b";")) {
            end
        } else {
            return;
        };
        if let Some(&next) = imports.get(n + 1)
            && f.next_effective(end + 1) != Some(next)
        {
            report.add(
                next,
                "NotGrouped",
                "Imported traits must be grouped together",
            );
        }
    }
}

/// The first token of the comments right above the import, or the import.
fn first_line(f: &PhpcsFile, open: usize, import: usize) -> usize {
    let mut first = import;
    let mut i = import - 1;
    while i > open {
        if f.is_space(i) {
            if f.line(i - 1) != f.line(i) && f.line(i + 1) != f.line(i) {
                break;
            }
        } else if f.is_empty(i) {
            if f.kind(i) == Kind::DocComment {
                i = f.doc_opener(i);
            }
            first = i;
        } else {
            break;
        }
        i -= 1;
    }
    first
}

/// "use A, B { ... }"
fn report_rules(f: &PhpcsFile, import: usize, (open, close): (usize, usize), report: &mut Report) {
    let breaks_line = |i: usize| f.line(i) != f.line(i + 1) && !f.is_space(i);
    if f.line(open) != f.line(import) && (import + 1..open).any(breaks_line) {
        let message = "The opening brace of a trait import statement must be on the same line as the USE keyword";
        report.add(open, "OpenBraceNewLine", message);
    }
    // the code behind i, when a comment is in between
    let next_behind_comment = |i: usize| {
        let next = f.next_effective(i + 1).filter(|&next| next + 1 < close);
        next.filter(|&next| f.next_non_space(i + 1) != Some(next))
    };
    if next_behind_comment(open).is_some_and(|next| f.line(next) != f.line(open) + 1) {
        let message =
            "First trait conflict resolution statement must be on the line after the opening brace";
        report.add(open, "SpaceAfterOpeningBrace", message);
    }
    for i in open + 1..close {
        if f.is_any_keyword(i, &[b"insteadof", b"as"]) {
            report_space_around(f, i, report);
        } else if f.is(i, b";")
            && next_behind_comment(i).is_some_and(|next| f.line(next) == f.line(i))
        {
            let message = "Each trait conflict resolution statement must be on a line by itself";
            report.add(i, "ConflictSameLine", message);
        }
    }
    let last = f.prev_effective(close).filter(|&last| last > open);
    if last.is_some_and(|last| {
        f.prev_non_space(close) != Some(last) && f.line(last) + 1 != f.line(close)
    }) {
        let message =
            "Closing brace must be on the line after the last trait conflict resolution statement";
        report.add(close, "SpaceBeforeClosingBrace", message);
    }
}

/// Reports the space between the "insteadof" or "as" and a comment.
fn report_space_around(f: &PhpcsFile, i: usize, report: &mut Report) {
    let word = text(f, i).to_uppercase();
    let name = if word == "AS" { "As" } else { "Insteadof" };
    let sides = [
        ("before", "Before", i - 1, f.prev_non_space(i)),
        ("after", "After", i + 1, f.next_non_space(i + 1)),
    ];
    for (side, code, space, other) in sides {
        let Some(other) = other.filter(|&other| f.is_empty(other)) else {
            continue;
        };
        if !f.is_space(space) || f.content(space) == b" " {
            continue;
        }
        let found = if f.line(other) == f.line(i) {
            f.length(space).to_string()
        } else {
            "newline".to_string()
        };
        let message =
            format!("Expected 1 space {side} {word} in trait import statement; {found} found");
        report.add(i, &format!("Space{code}{name}"), message);
    }
}
