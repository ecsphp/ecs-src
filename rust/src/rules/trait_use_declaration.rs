use crate::array_items::{set_space_after, set_space_before};
use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{after_last_break, class_body_open, line_breaks, through_first_break};
use crate::phpcs::{column, line_end};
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
