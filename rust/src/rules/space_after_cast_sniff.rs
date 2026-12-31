use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{cast_close, width};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report, report_comment_after};
use crate::sniff_options::{flag, size};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts one space after a cast: "(int)$a" to "(int) $a".
#[derive(Clone, Copy)]
pub struct SpaceAfterCastSniff {
    pub spacing: usize,
    pub ignore_newlines: bool,
}

impl Default for SpaceAfterCastSniff {
    fn default() -> Self {
        Self {
            spacing: 1,
            ignore_newlines: false,
        }
    }
}

impl Fixer for SpaceAfterCastSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Formatting\SpaceAfterCastSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Formatting/SpaceAfterCastSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            spacing: size(options, "spacing", self.spacing),
            ignore_newlines: flag(options, "ignoreNewlines", self.ignore_newlines),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if let Some(close) = cast_close(s, i) {
                changed |= put_space_after(s, close, self.spacing, self.ignore_newlines);
                i = close;
            }
            i += 1;
        }
        changed
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        let is_cast = |&i: &usize| {
            f.kind(i) == Kind::Punct && f.orig(i).len() > 1 && f.orig(i).starts_with(b"(")
        };
        for i in (0..f.len()).filter(is_cast) {
            let options = (self.spacing, self.ignore_newlines);
            report_comment_after(f, &mut report, i, "cast statement", options);
        }
        report.into_errors()
    }
}

/// Puts spacing spaces between the token at i and what follows it. A comment
/// in between, and a line break with ignore_newlines, stay.
pub(super) fn put_space_after(
    s: &mut Stream,
    i: usize,
    spacing: usize,
    ignore_newlines: bool,
) -> bool {
    let Some(next) = s.next_meaningful(i) else {
        return false;
    };
    let has_space = s.kind(i + 1) == Kind::Whitespace;
    let has_newline = has_space && s.at(i + 1).value.contains(&b'\n');
    if ignore_newlines && has_newline {
        return false;
    }
    if next != i + 1 && (!has_space || next != i + 2) {
        return false;
    }
    if !has_space {
        if spacing == 0 {
            return false;
        }
        s.insert_at(next, Token::new(Kind::Whitespace, b" ".repeat(spacing)));
        return true;
    }
    if !has_newline && width(s, i + 1) == spacing {
        return false;
    }
    if spacing == 0 {
        s.remove_at(i + 1);
    } else {
        s.set_value(i + 1, b" ".repeat(spacing));
    }
    true
}
