use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_report::{CodingError, Report};
use crate::sniff_options::{flag, size};
use crate::stream::Stream;

/// Spaces the head of a for loop: "for ( $i = 0;$i < 1 ; $i++ )" to "for ($i = 0; $i < 1; $i++)".
#[derive(Clone, Copy, Default)]
pub struct ForLoopDeclaration {
    pub required_spaces_after_open: usize,
    pub required_spaces_before_close: usize,
    pub ignore_newlines: bool,
}

impl Fixer for ForLoopDeclaration {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ForLoopDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/ControlStructures/ForLoopDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            required_spaces_after_open: size(
                options,
                "requiredSpacesAfterOpen",
                self.required_spaces_after_open,
            ),
            required_spaces_before_close: size(
                options,
                "requiredSpacesBeforeClose",
                self.required_spaces_before_close,
            ),
            ignore_newlines: flag(options, "ignoreNewlines", self.ignore_newlines),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(s, |f, i| f.is_keyword(i, b"for"), |f, i| self.process(f, i))
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for i in (0..f.len()).filter(|&i| f.is_keyword(i, b"for")) {
            let open = f.next(i, |j| f.is(j, b"("));
            let Some((open, close)) = open.and_then(|open| Some((open, f.closer(open)?))) else {
                continue;
            };
            let prev = f.prev_non_space(close).unwrap_or(open);
            if self.ignore_newlines || f.line(prev) == f.line(close) || !f.is_empty(prev) {
                continue;
            }
            let wanted = self.required_spaces_before_close;
            let message = if wanted > 0 {
                format!("Expected {wanted} spaces before closing bracket; newline found")
            } else if f.is_space(close - 1) {
                "Whitespace found before closing bracket of FOR loop".to_string()
            } else {
                continue;
            };
            report.add(close, "SpacingBeforeClose", message);
        }
        report.into_errors()
    }
}

impl ForLoopDeclaration {
    fn process(&self, f: &PhpcsFixer, i: usize) {
        let Some(open) = f.next(i, |j| f.is(j, b"(")) else {
            return;
        };
        let Some(close) = f.closer(open) else {
            return;
        };
        // PHP_CodeSniffer finds nothing and reads that as the first token
        let after = |from: usize, end: usize| (from..end).find(|&j| !f.is_space(j)).unwrap_or(0);
        let before =
            |from: usize, end: usize| (end..=from).rev().find(|&j| !f.is_space(j)).unwrap_or(0);
        let pad = |n: usize| b" ".repeat(n);
        let (wanted_after, wanted_before) = (
            self.required_spaces_after_open,
            self.required_spaces_before_close,
        );

        if wanted_after == 0 && f.is_space(open + 1) {
            let next = after(open + 1, close);
            if !self.ignore_newlines || f.line(next) == f.line(open) {
                f.changeset(|| {
                    (open + 1..close)
                        .take_while(|&j| f.is_space(j))
                        .for_each(|j| f.clear(j));
                });
            }
        } else if wanted_after > 0 {
            let next = after(open + 1, close);
            let is_newline = f.line(open) != f.line(next);
            let found = if !is_newline && f.is_space(open + 1) {
                f.length(open + 1)
            } else {
                0
            };
            if (is_newline || found != wanted_after) && (!is_newline || !self.ignore_newlines) {
                if !is_newline && found == 0 {
                    f.add(open, &pad(wanted_after));
                } else {
                    f.changeset(|| {
                        f.replace(open + 1, pad(wanted_after));
                        (open + 2..next).for_each(|j| f.clear(j));
                    });
                }
            }
        }

        let prev = before(close - 1, open);
        let is_fixable = f.line(prev) == f.line(close) || !f.is_empty(prev);
        if wanted_before == 0
            && f.is_space(close - 1)
            && (!self.ignore_newlines || f.line(prev) == f.line(close))
        {
            if is_fixable {
                f.changeset(|| {
                    (open + 1..close)
                        .rev()
                        .take_while(|&j| f.is_space(j))
                        .for_each(|j| f.clear(j));
                });
            }
        } else if wanted_before > 0 {
            let is_newline = f.line(close) != f.line(prev);
            let found = if !is_newline && f.is_space(close - 1) {
                f.length(close - 1)
            } else {
                0
            };
            if (is_newline || found != wanted_before)
                && (!is_newline || !self.ignore_newlines)
                && is_fixable
            {
                if !is_newline && found == 0 {
                    f.add_before(close, &pad(wanted_before));
                } else {
                    f.changeset(|| {
                        f.replace(close - 1, pad(wanted_before));
                        (prev + 1..close - 1).for_each(|j| f.clear(j));
                    });
                }
            }
        }

        let mut count = 0;
        let mut semicolon = open;
        while count < 2 {
            let Some(found) = (semicolon + 1..close).find(|&j| f.is(j, b";")) else {
                return;
            };
            semicolon = found;
            if f.enclosing_scope(semicolon)
                .is_some_and(|scope| scope > open)
            {
                continue;
            }
            count += 1;
            let prev = before(semicolon - 1, open);
            if (count != 1 || prev != open) && f.is_space(semicolon - 1) {
                f.changeset(|| (prev + 1..semicolon).for_each(|j| f.clear(j)));
            }
            let next = after(semicolon + 1, close + 1);
            if count == 2 && next == close {
                continue;
            }
            if !f.is_space(semicolon + 1) && !f.is(semicolon + 1, b";") {
                f.add(semicolon, b" ");
            } else if f.is_space(semicolon + 1) && !f.is(next, b";") {
                let is_newline = f.line(semicolon) != f.line(next);
                if (is_newline || f.length(semicolon + 1) != 1)
                    && (!is_newline || !self.ignore_newlines)
                {
                    f.changeset(|| {
                        f.replace(semicolon + 1, b" ");
                        (semicolon + 2..next).for_each(|j| f.clear(j));
                    });
                }
            }
        }
    }
}
