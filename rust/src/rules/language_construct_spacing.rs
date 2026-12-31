use std::path::Path;

use crate::calls::space;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report, show_breaks};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts one space after a language construct: "return   $a" -> "return $a".
/// One glued to "(" or ";" stays.
pub struct LanguageConstructSpacing;

impl Fixer for LanguageConstructSpacing {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\LanguageConstructSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/WhiteSpace/LanguageConstructSpacingSniff.php"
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
            let is_yield_from = is_yield_from(s, i);
            if is_yield_from && !s.at(i).value.iter().any(|c| matches!(c, b'/' | b'#')) {
                let v = &s.at(i).value;
                let fixed = [&v[..5], b" ", &v[v.len() - 4..]].concat();
                if fixed != *v {
                    s.set_value(i, fixed);
                    changed = true;
                }
            }
            if (is_yield_from || s.is_any_keyword(Some(i), CONSTRUCTS)) && has_content(s, i) {
                changed |= set_space_after(s, i);
            }
        }
        changed
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for i in (0..f.len()).filter(|&i| f.is_keyword(i, b"yield")) {
            let from = f.next_effective(i + 1);
            let Some(from) = from.filter(|&from| f.is_keyword(from, b"from")) else {
                continue;
            };
            if (i + 1..from).any(|j| !f.is_space(j)) {
                let found: Vec<u8> = (i..=from).flat_map(|j| f.content(j).to_vec()).collect();
                let found = show_breaks(&String::from_utf8_lossy(&found));
                let message = format!(
                    "Language constructs must be followed by a single space; expected 1 space between YIELD FROM found \"{found}\""
                );
                report.add(i, "IncorrectYieldFromWithComment", message);
            }
        }
        report.into_errors()
    }
}

const CONSTRUCTS: &[&[u8]] = &[
    b"echo",
    b"print",
    b"return",
    b"include",
    b"include_once",
    b"require",
    b"require_once",
    b"new",
    b"yield",
    b"throw",
    b"namespace",
    b"use",
    b"goto",
];

fn is_yield_from(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    t.kind == Kind::Keyword && t.value.len() > 5 && t.value[..5].eq_ignore_ascii_case(b"yield")
}

/// False at the end of the file and for the operator in "namespace\Foo".
fn has_content(s: &Stream, i: usize) -> bool {
    s.next_non_whitespace(i).is_some()
        && !(s.is_keyword(Some(i), b"namespace") && s.is_punct(s.next_meaningful(i), b"\\"))
}

fn set_space_after(s: &mut Stream, i: usize) -> bool {
    if s.kind(i + 1) == Kind::Whitespace {
        if s.at(i + 1).value == b" " {
            return false;
        }
        s.set_value(i + 1, b" ");
        return true;
    }
    if s.is_any_punct(Some(i + 1), &[b"(", b";"]) {
        return false;
    }
    s.insert_at(i + 1, space());
    true
}
