use std::path::Path;

use super::squiz_switch_declaration_sniff::next_case;
use super::switch_case_space::case_colon;
use crate::array_items::set_space_after;
use crate::calls::{punct, relex};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{after_last_break, through_first_break};
use crate::interpolation::{code_tokens, string_end};
use crate::json::Value;
use crate::phpcs::{column, expand_tabs, line_end};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report};
use crate::sniff_options::size;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Lays out the cases of a switch: "case" in lower case and with one space after
/// it, a ":" right after the value, the body on the next line and the "break" on
/// a line of its own.
#[derive(Clone, Copy)]
pub struct Psr2SwitchDeclaration {
    pub indent: usize,
}

impl Default for Psr2SwitchDeclaration {
    fn default() -> Self {
        Self { indent: 4 }
    }
}

impl Fixer for Psr2SwitchDeclaration {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\ControlStructures\SwitchDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/ControlStructures/SwitchDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            indent: size(options, "indent", self.indent),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let switches = code_tokens(s)
            .into_iter()
            .filter(|&i| s.is_keyword(Some(i), b"switch"));
        // from the end, so that the indexes stay valid
        for switch in switches.collect::<Vec<_>>().into_iter().rev() {
            changed |= fix_switch(s, switch, self.indent);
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
        for i in (0..f.len()).filter(|&i| f.scopes().codes[i] == "switch") {
            report_switch(f, i, &mut report);
        }
        report.into_errors()
    }
}

fn report_switch(f: &PhpcsFile, switch: usize, report: &mut Report) {
    let scopes = f.scopes();
    let Some(end) = scopes.scopes[switch].closer else {
        return;
    };
    let mut next = next_case(f, switch + 1, end);
    while let Some(case) = next {
        next = next_case(f, case + 1, end);
        let (Some(open), Some(close)) = (scopes.scopes[case].opener, scopes.scopes[case].closer)
        else {
            continue;
        };
        if scopes.codes[open] == "{" {
            let kind = scopes.codes[case].to_uppercase();
            let message = format!("{kind} statements must not use a braced block after the colon");
            report.add(case, "WrongOpener", message);
        }
        let first = f.next_non_space(open + 1).filter(|&i| i < close);
        let is_empty = first.is_some_and(|i| matches!(scopes.codes[i], "case" | "default"));
        if scopes.codes[case] != "case" || is_empty {
            continue;
        }
        if let Some(following) = next_case(f, open + 1, close)
            && !f.prev_non_space(following).is_some_and(|i| f.is_empty(i))
            && !is_terminated(f, open + 1, following)
        {
            let message =
                "There must be a comment when fall-through is intentional in a non-empty case body";
            report.add(case, "TerminatingComment", message);
        }
    }
}

/// SwitchDeclarationSniff::findNestedTerminator: every way through the code from
/// start to end leaves the case.
fn is_terminated(f: &PhpcsFile, start: usize, end: usize) -> bool {
    let scopes = f.scopes();
    let before = |i: usize| f.prev_effective(i).filter(|&i| i >= start);
    let Some(last) = before(end) else {
        return false;
    };
    if f.is(last, b";") {
        let statement = scopes.start_of_statement(f, last - 1);
        return matches!(
            scopes.codes[statement],
            "return" | "break" | "continue" | "throw" | "exit" | "goto"
        );
    }
    if !f.is(last, b"}") {
        return false;
    }
    let mut has_else = false;
    let mut has_open_catch = false;
    let mut current = Some(last);
    while let Some(close) = current.filter(|&i| f.is(i, b"}")) {
        let Some(open) = scopes.scopes[close].opener else {
            return false;
        };
        let Some(mut keyword) = before(open) else {
            return false;
        };
        if f.is(keyword, b")") {
            let owner = f.partner(keyword).and_then(|i| scopes.paren_owner(i));
            let Some(owner) = owner else {
                return false;
            };
            keyword = owner;
        }
        let is_body_terminated = || is_terminated(f, open + 1, close);
        match scopes.codes[keyword] {
            "if" => return has_else && is_body_terminated(),
            "try" => return !has_open_catch && is_body_terminated(),
            "switch" => return is_switch_terminated(f, keyword),
            code @ ("else" | "elseif") => {
                if !is_body_terminated() {
                    return false;
                }
                has_else |= code == "else";
            }
            "finally" => {
                if is_body_terminated() {
                    return true;
                }
            }
            "catch" => has_open_catch |= !is_body_terminated(),
            _ => return false,
        }
        current = before(keyword);
    }
    true
}

/// The switch has a "default", and none of its cases goes on behind it.
fn is_switch_terminated(f: &PhpcsFile, switch: usize) -> bool {
    let scopes = f.scopes();
    let Some(end) = scopes.scopes[switch].closer else {
        return false;
    };
    let mut has_default = false;
    let mut next = next_case(f, switch + 1, end);
    while let Some(case) = next {
        next = next_case(f, case + 1, end);
        has_default |= scopes.codes[case] == "default";
        let Some(open) = scopes.scopes[case].opener else {
            return false;
        };
        let first = f.next_effective(open + 1);
        if first.is_some_and(|i| matches!(scopes.codes[i], "case" | "default")) {
            continue;
        }
        let end_of_case = next_case(f, open + 1, end).unwrap_or(end);
        if !is_terminated(f, open + 1, end_of_case) {
            return false;
        }
    }
    has_default
}

/// A "case" or "default" of a switch.
struct Case {
    keyword: usize,
    /// The ":", ";" or "?>" after the value
    colon: usize,
    /// The first "break", "return", ... or the end of the switch
    end: usize,
    /// No earlier case falls through to the "break"
    owns_end: bool,
    /// The whole body is one "{ }"
    is_block: bool,
}

fn fix_switch(s: &mut Stream, switch: usize, indent: usize) -> bool {
    let column = column(s, switch);
    let mut changed = false;
    let mut cases = find_cases(s, switch);
    let mut n = 0;
    while n < cases.len() {
        let colon = cases[n].colon;
        if s.kind(colon) == Kind::CloseTag && !cases[n].is_block {
            add_colon(s, colon);
            changed = true;
            cases = find_cases(s, switch);
        }
        if fix_case(s, &cases[n], column, indent) {
            changed = true;
            cases = find_cases(s, switch);
        }
        n += 1;
    }
    changed
}

fn fix_case(s: &mut Stream, case: &Case, switch_column: usize, indent: usize) -> bool {
    let mut changed = false;
    // from the end, so that the indexes stay valid
    if !case.is_block {
        if case.owns_end {
            changed = align_end(s, case, indent);
        }
        changed |= break_before_body(s, case, switch_column + 2 * indent);
        changed |= fix_colon(s, case.colon);
    }
    let i = case.keyword;
    if s.is_keyword(Some(i), b"case") {
        changed |= set_space_after(s, i, b" ");
    }
    let lower = s.at(i).value.to_ascii_lowercase();
    if s.at(i).value != lower {
        s.set_value(i, lower);
        changed = true;
    }
    changed
}

/// Puts the "break" on a line of its own, one level deeper than the case.
fn align_end(s: &mut Stream, case: &Case, indent: usize) -> bool {
    let target = column(s, case.keyword) + indent;
    let mut end = case.end;
    let mut changed = false;
    if s.kind(end - 1) != Kind::Whitespace {
        s.insert_at(end, Token::new(Kind::Whitespace, b""));
        end += 1;
    }
    let mut v = s.at(end - 1).value.to_vec();
    if !s.at(end - 1).has_newline() {
        // PHP lexes a blank after "<?php" as part of the tag
        let is_tag = s.kind(end - 2) == Kind::OpenTag;
        let at = usize::from(is_tag && !v.is_empty());
        v.splice(at..at, line_end(s).iter().copied());
        changed = true;
    }
    let indent = after_last_break(&v);
    let width = expand_tabs(indent, 0).1;
    let start = v.len() - indent.len();
    if width > target {
        v.truncate(start);
    }
    if width != target {
        let missing = if width < target {
            target - width
        } else {
            target
        };
        v.resize(v.len() + missing, b' ');
        changed = true;
    }
    s.set_value(end - 1, v);
    changed
}

/// The body starts on the line after the colon.
fn break_before_body(s: &mut Stream, case: &Case, body_column: usize) -> bool {
    let mut body = case.colon + 1;
    while s.at(body).is_trivia() {
        if s.at(body).is_comment() && s.at(body).has_newline() {
            return false;
        }
        body += 1;
        if s.at(body - 1).has_newline() {
            break;
        }
    }
    if s.at(body - 1).has_newline() && body - 1 > case.colon {
        let v = &s.at(body - 1).value;
        let one = [through_first_break(v), after_last_break(v)].concat();
        if one == *v {
            return false;
        }
        s.set_value(body - 1, one);
        return true;
    }
    let indent = vec![b' '; body_column];
    let line_start = [line_end(s), &indent].concat();
    if s.kind(body - 1) == Kind::Whitespace {
        let v = [&s.at(body - 1).value[..], &line_start].concat();
        s.set_value(body - 1, v);
    } else {
        s.insert_at(body, Token::new(Kind::Whitespace, line_start));
    }
    true
}

/// "case 1 ?>" -> "case 1: ?>"
fn add_colon(s: &mut Stream, close_tag: usize) {
    let mut value = s.prev_non_whitespace(close_tag);
    if value.is_some_and(|value| s.at(value).is_line_comment()) {
        value = s.prev_meaningful(close_tag);
    }
    s.insert_at(value.map_or(close_tag, |value| value + 1), punct(b":"));
}

fn fix_colon(s: &mut Stream, colon: usize) -> bool {
    let mut changed = s.is_punct(Some(colon), b";");
    if changed {
        s.set_value(colon, b":");
    }
    if s.is_phpcs_space(colon - 1) {
        s.drop_phpcs_space(colon - 1);
        changed = true;
    }
    changed
}

fn find_cases(s: &Stream, switch: usize) -> Vec<Case> {
    let mut cases = Vec::new();
    let Some((open, close)) = switch_body(s, switch) else {
        return cases;
    };
    // cases from here on fall through to the next "break"
    let mut group = 0;
    let mut i = open + 1;
    while i < close {
        if s.is_any_keyword(Some(i), &[b"case", b"default"]) {
            let Some(colon) = label_end(s, i).filter(|&colon| colon < close) else {
                return cases;
            };
            cases.push(Case {
                keyword: i,
                colon,
                end: close,
                owns_end: false,
                is_block: s.is_punct(s.next_meaningful(colon), b"{"),
            });
            i = colon;
        } else if ends_case(s, i) {
            let owns_end = cases[group..].iter().all(|case| !case.is_block);
            for case in &mut cases[group..] {
                case.end = i;
            }
            if let Some(case) = cases.get_mut(group) {
                case.owns_end = owns_end;
            }
            group = cases.len();
        } else if s.kind(i) == Kind::Keyword {
            i = skip_scope(s, i).unwrap_or(i);
        }
        i = string_end(s, i).unwrap_or(i) + 1;
    }
    cases
}

fn switch_body(s: &Stream, switch: usize) -> Option<(usize, usize)> {
    let close = s.match_forward(s.next_meaningful(switch)?)?;
    let open = s.next_meaningful(close)?;
    if s.is_punct(Some(open), b"{") {
        return Some((open, s.match_forward(open)?));
    }
    s.is_punct(Some(open), b":")
        .then(|| Some((open, alternative_end(s, switch)?)))?
}

/// The ":", ";" or "?>" after the value of the case at i.
fn label_end(s: &Stream, i: usize) -> Option<usize> {
    let colon = if s.is_keyword(Some(i), b"default") {
        s.next_meaningful(i)
            .filter(|&n| s.is_any_punct(Some(n), &[b":", b";"]))
    } else {
        case_colon(s, i)
    };
    let end = colon.unwrap_or(s.len());
    (i..end).find(|&j| s.kind(j) == Kind::CloseTag).or(colon)
}

fn ends_case(s: &Stream, i: usize) -> bool {
    const ENDS: &[&[u8]] = &[b"break", b"return", b"continue", b"throw", b"goto"];
    let t = s.at(i);
    let is_exit = t.kind == Kind::Ident
        && (t.value.eq_ignore_ascii_case(b"exit") || t.value.eq_ignore_ascii_case(b"die"));
    // PHP makes one name of "\exit", which ends no case
    let is_qualified = i > 0 && s.is_punct(Some(i - 1), b"\\");
    s.is_any_keyword(Some(i), ENDS) || is_exit && !s.is_member_name(i) && !is_qualified
}

const ALTERNATIVES: &[(&[u8], &[u8])] = &[
    (b"if", b"endif"),
    (b"elseif", b"endif"),
    (b"else", b"endif"),
    (b"for", b"endfor"),
    (b"foreach", b"endforeach"),
    (b"while", b"endwhile"),
    (b"switch", b"endswitch"),
    (b"declare", b"enddeclare"),
];

const BRACES_ONLY: &[&[u8]] = &[
    b"try",
    b"catch",
    b"finally",
    b"do",
    b"match",
    b"function",
    b"class",
    b"interface",
    b"trait",
    b"enum",
];

/// The end of the body or the single statement of the keyword at i, None when
/// another keyword with a body comes first.
fn skip_scope(s: &Stream, i: usize) -> Option<usize> {
    let has_alternative = ALTERNATIVES.iter().any(|a| s.is_keyword(Some(i), a.0));
    if !has_alternative && !s.is_any_keyword(Some(i), BRACES_ONLY) {
        return None;
    }
    let mut j = i + 1;
    while j < s.len() {
        if s.is_punct(Some(j), b"(") {
            j = s.match_forward(j)?;
        } else if s.is_punct(Some(j), b"{") {
            return s.match_forward(j);
        } else if s.is_punct(Some(j), b":") && has_alternative {
            return alternative_end(s, i);
        } else if s.is_any_punct(Some(j), &[b";", b"}"]) || s.kind(j) == Kind::CloseTag {
            return Some(j - 1);
        } else if s.is_any_keyword(Some(j), &[b"function", b"class"]) {
            j = skip_scope(s, j)?;
        } else if ALTERNATIVES.iter().any(|a| s.is_keyword(Some(j), a.0))
            || s.is_any_keyword(Some(j), BRACES_ONLY)
        {
            return None;
        }
        j = string_end(s, j).unwrap_or(j) + 1;
    }
    None
}

/// The "endif", "endfor", ... of the keyword at i.
fn alternative_end(s: &Stream, i: usize) -> Option<usize> {
    let end = ALTERNATIVES.iter().find(|a| s.is_keyword(Some(i), a.0))?.1;
    let start = &end[3..];
    let mut depth = 1;
    for j in i + 1..s.len() {
        if s.is_keyword(Some(j), start) {
            let close = s.next_meaningful(j).and_then(|open| s.match_forward(open));
            let colon = close.and_then(|close| s.next_meaningful(close));
            depth += usize::from(s.is_punct(colon, b":"));
        } else if s.is_keyword(Some(j), end) {
            depth -= 1;
            if depth == 0 {
                return Some(j);
            }
        }
    }
    None
}
