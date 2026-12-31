use std::path::Path;

use crate::calls::space;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_names::function_paren;
use crate::phpcs_report::{CodingError, Report};
use crate::stream::Stream;
use crate::token::Kind;

/// Formats a return type as "): type". A comment in either gap stays.
pub struct ReturnTypeDeclarationSniff;

impl Fixer for ReturnTypeDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Functions\ReturnTypeDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Functions/ReturnTypeDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            let Some(colon) = return_type_colon(s, i) else {
                continue;
            };
            let Some(name) = s.next_meaningful(colon) else {
                continue;
            };
            let is_spaced = name == colon + 2 && s.at(colon + 1).value == b" ";
            if !is_spaced && s.next_non_whitespace(colon) == Some(name) {
                for j in (colon + 1..name).rev() {
                    s.remove_at(j);
                }
                s.insert_at(colon + 1, space());
                changed = true;
            }
            if s.kind(colon - 1) == Kind::Whitespace
                && let Some(close) = s.prev_non_whitespace(colon)
                && s.is_punct(Some(close), b")")
            {
                for j in (close + 1..colon).rev() {
                    s.remove_at(j);
                }
                changed = true;
            }
        }
        changed
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for i in 0..f.len() {
            let Some(colon) = colon_of(f, i) else {
                continue;
            };
            let Some(name) = f.next_effective(colon + 1) else {
                continue;
            };
            if f.next_non_space(colon + 1) != Some(name) {
                let message = "There must be a single space between the colon and type in a return type declaration";
                report.add(name, "SpaceBeforeReturnType", message);
            }
            if !f.is(f.prev_non_space(colon), b")") {
                let message =
                    "There must not be a space before the colon in a return type declaration";
                report.add(colon, "SpaceBeforeColon", message);
            }
        }
        report.into_errors()
    }
}

fn colon_of(f: &PhpcsFile, function: usize) -> Option<usize> {
    if !f.is_any_keyword(function, &[b"function", b"fn"]) {
        return None;
    }
    let mut next = f.next_effective(f.closer(function_paren(f, function)?)? + 1)?;
    if f.is_keyword(next, b"use") {
        let open = f.next_effective(next + 1)?;
        next = f.next_effective(f.closer(open)? + 1)?;
    }
    f.is(next, b":").then_some(next)
}

/// The ":" of the return type of the function whose keyword is at i.
pub(super) fn return_type_colon(s: &Stream, i: usize) -> Option<usize> {
    if !s.is_any_keyword(Some(i), &[b"function", b"fn"]) {
        return None;
    }
    let mut open = s.next_meaningful(i)?;
    if s.at(open).value == b"&" {
        open = s.next_meaningful(open)?;
    }
    if s.kind(open) != Kind::Punct {
        open = s.next_meaningful(open)?;
    }
    let mut next = after_parentheses(s, open)?;
    if s.is_keyword(Some(next), b"use") {
        next = after_parentheses(s, s.next_meaningful(next)?)?;
    }
    s.is_punct(Some(next), b":").then_some(next)
}

fn after_parentheses(s: &Stream, open: usize) -> Option<usize> {
    if !s.is_punct(Some(open), b"(") {
        return None;
    }
    s.next_meaningful(s.match_forward(open)?)
}
