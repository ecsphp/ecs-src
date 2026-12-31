use std::path::Path;

use super::opening_function_brace_kernighan_ritchie_sniff::shares_line;
use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{after_last_break, function_body};
use crate::json::Value;
use crate::phpcs::{column, expand_tabs, line_end};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_functions::{Function, report_brace_spacing};
use crate::phpcs_report::{CodingError, Report};
use crate::signatures::is_closure;
use crate::sniff_options::flag;
use crate::statements::{breaks_between, line_start};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts the "{" of a function or method on its own line, below the function.
pub struct OpeningFunctionBraceBsdAllmanSniff {
    pub check_functions: bool,
    pub check_closures: bool,
}

impl Default for OpeningFunctionBraceBsdAllmanSniff {
    fn default() -> Self {
        Self {
            check_functions: true,
            check_closures: false,
        }
    }
}

impl Fixer for OpeningFunctionBraceBsdAllmanSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceBsdAllmanSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Functions/OpeningFunctionBraceBsdAllmanSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            check_functions: flag(options, "checkFunctions", self.check_functions),
            check_closures: flag(options, "checkClosures", self.check_closures),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let is_checked = |s: &Stream, i: usize| {
            if is_closure(s, i) {
                self.check_closures
            } else {
                self.check_functions
            }
        };
        let eol = line_end(s);
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if let Some((open, _)) = function_body(s, i).filter(|_| is_checked(s, i)) {
                changed |= fix_brace(s, i, open, eol);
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
        for function in (0..f.len()).filter_map(|i| Function::at(f, i)) {
            let is_checked = if function.is_closure {
                self.check_closures
            } else {
                self.check_functions
            };
            if is_checked {
                report_brace_spacing(f, &function, &mut report);
            }
        }
        report.into_errors()
    }
}

fn fix_brace(s: &mut Stream, function: usize, open: usize, eol: &[u8]) -> bool {
    let breaks_after = shares_line(s, open, false);
    let Some(last) = s.prev_meaningful(open) else {
        return false;
    };
    if breaks_after {
        s.insert_at(open + 1, Token::new(Kind::Whitespace, eol));
    }
    let breaks = breaks_between(s, last, open);
    let has_space = s.kind(open - 1) == Kind::Whitespace;
    if breaks > 1 && s.prev_non_whitespace(open) != Some(last) {
        return breaks_after;
    }
    let line = line_start(s, function);
    let blanks = line
        .iter()
        .take_while(|c| matches!(c, b' ' | b'\t'))
        .count();
    let indent = vec![b' '; expand_tabs(&line[..blanks], 0).1];
    if breaks == 1 {
        if column(s, open) == indent.len() || !has_space || !s.at(open - 1).has_newline() {
            return breaks_after;
        }
        let v = &s.at(open - 1).value;
        let kept = v[..v.len() - after_last_break(v).len()].to_vec();
        s.set_value(open - 1, [kept, indent].concat());
        return true;
    }
    let found = if breaks == 0 || column(s, open) != indent.len() {
        indent
    } else {
        after_last_break(&s.at(open - 1).value).to_vec()
    };
    let space = Token::new(Kind::Whitespace, [eol, &found].concat());
    if has_space {
        s.set(open - 1, space);
    } else {
        s.insert_at(open, space);
    }
    true
}
