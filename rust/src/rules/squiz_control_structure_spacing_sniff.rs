use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::{DocPart, PhpcsFile, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space inside of the parentheses of a control structure and the
/// blank lines at both ends of its body, and wants a blank line after it.
pub struct SquizControlStructureSpacingSniff;

impl Fixer for SquizControlStructureSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\ControlStructureSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/ControlStructureSpacingSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(s, is_structure, fix_spacing)
    }
}

fn is_structure(f: &PhpcsFile, i: usize) -> bool {
    let structures: &[&[u8]] = &[
        b"if", b"while", b"foreach", b"for", b"switch", b"do", b"else", b"elseif", b"try",
        b"catch", b"finally", b"match",
    ];
    f.is_any_keyword(i, structures)
}

fn fix_spacing(f: &PhpcsFixer, keyword: usize) {
    if let Some(close) = f.scopes().paren_closer(keyword)
        && let Some(open) = f.partner(close)
    {
        if f.is_space(open + 1) {
            f.clear(open + 1);
        }
        if f.line(open) == f.line(close) && f.is_space(close - 1) {
            f.clear(close - 1);
        }
    }
    let Some((open, close)) = body(f, keyword) else {
        return;
    };
    let is_skipped = |i: usize| {
        let is_blank = f.kind(i) == Kind::InlineHtml && trim(f.content(i)).is_empty();
        let is_behind = f.line(i) == f.line(open) && (f.is_empty(i) || f.kind(i) == Kind::CloseTag);
        f.is_space(i) || is_blank || is_behind
    };
    let Some(first) = f.next(open + 1, |i| !is_skipped(i)) else {
        return;
    };
    if !has_own_spacing(f, first) && f.line(first) >= f.line(open) + 2 {
        clear_lines_between(f, open, first);
    }
    if first != close {
        trim_end(f, close);
    }
    let mut end = close;
    if f.is_keyword(keyword, b"match") {
        let next = f.next_effective(close + 1);
        end = next.filter(|&i| f.is_any(i, &[b";", b","])).unwrap_or(end);
    }
    fix_space_after(f, keyword, end);
}

fn trim_end(f: &PhpcsFixer, close: usize) {
    let last = f.prev_non_space(close).unwrap_or(0);
    let last_code = f.prev_effective(close).unwrap_or(0);
    let owner = f.scopes().scopes[last_code].condition.unwrap_or(last);
    if !has_own_spacing(f, owner) && f.line(last) + 2 <= f.line(close) {
        clear_lines_between(f, last, close);
    }
}

/// Removes the lines between the one of start and the one of end.
fn clear_lines_between(f: &PhpcsFixer, start: usize, end: usize) {
    f.changeset(|| {
        for i in (start + 1..end).take_while(|&i| f.line(i) != f.line(end)) {
            if f.line(i) != f.line(start) {
                f.clear(i);
            }
        }
    });
}

fn fix_space_after(f: &PhpcsFixer, keyword: usize, end: usize) {
    let is_comment = |i: usize| f.kind(i) == Kind::Comment || f.is_annotation(i);
    let mut next = f.next_non_space(end + 1).unwrap_or(0);
    if is_comment(next) {
        let code = f.next_effective(end + 1).unwrap_or(0);
        if f.is_any_keyword(code, &[b"else", b"elseif"]) || f.line(next) == f.line(end) {
            next = code;
        }
    }
    if (f.is_keyword(next, b"else") && f.is_keyword(keyword, b"if"))
        || (f.is_keyword(next, b"while") && f.is_keyword(keyword, b"do"))
        || f.kind(next) == Kind::CloseTag
    {
        return;
    }
    let scope = f.scopes().scopes[next];
    if let Some(owner) = scope.condition.filter(|&owner| owner != next)
        && scope.opener.is_some_and(|open| open != next)
    {
        // the end of the body around
        if f.is_keyword(owner, b"function") {
            let conditions = f.scopes().conditions(keyword);
            let is_inner = conditions.iter().any(|&i| f.is_keyword(i, b"function"))
                || f.scopes().paren(keyword).is_some();
            if !is_closure(f, owner) || is_inner {
                return;
            }
        }
        if f.line(next) != f.line(end) + 1 {
            f.changeset(|| {
                for i in (end + 1..next).take_while(|&i| f.line(i) != f.line(next)) {
                    f.clear(i);
                }
                f.append(end, f.eol);
            });
        }
        return;
    }
    if f.is_any_keyword(next, &[b"else", b"elseif", b"catch", b"finally"])
        || f.line(next) != f.line(end) + 1
    {
        return;
    }
    let behind = f.next_non_space(end + 1).unwrap_or(0);
    let is_behind = is_comment(behind) && f.line(behind) == f.line(end);
    f.append(if is_behind { behind } else { end }, f.eol);
}

/// Other sniffs look after the space around the token.
fn has_own_spacing(f: &PhpcsFile, i: usize) -> bool {
    f.doc(i) == Some(DocPart::Open)
        || (f.is_keyword(i, b"function") && !is_closure(f, i))
        || (f.is_class_like(i) && !f.is_anonymous_class(i))
}

fn is_closure(f: &PhpcsFile, i: usize) -> bool {
    f.is_closure(i) && body(f, i).is_some()
}

/// The ends of the body of the keyword at i.
fn body(f: &PhpcsFile, i: usize) -> Option<(usize, usize)> {
    let scope = f.scopes().scopes[i];
    let is_own = scope.condition == Some(i);
    is_own.then_some((scope.opener?, scope.closer?))
}
