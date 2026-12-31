use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report, text};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space between "++" or "--" and what it changes.
pub struct IncrementDecrementSpacingSniff;

impl Fixer for IncrementDecrementSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\IncrementDecrementSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/WhiteSpace/IncrementDecrementSpacingSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if !s.is_any_punct(Some(i), &[b"++", b"--"]) {
                i += 1;
                continue;
            }
            let space = match s.next_meaningful(i).filter(|&next| starts_name(s, next)) {
                Some(next) => (next == i + 2).then_some(i + 1),
                None => s
                    .prev_meaningful(i)
                    .filter(|&prev| prev + 2 == i && ends_operand(s, prev))
                    .map(|prev| prev + 1),
            };
            match space.filter(|&at| s.kind(at) == Kind::Whitespace) {
                Some(at) => {
                    s.remove_at(at);
                    changed = true;
                }
                None => i += 1,
            }
        }
        changed
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for i in (0..f.len()).filter(|&i| f.is_any(i, &[b"++", b"--"])) {
            let (name, code) = if f.is(i, b"++") {
                ("increment", "SpaceAfterIncrement")
            } else {
                ("decrement", "SpaceAfterDecrement")
            };
            let is_name = |&j: &usize| matches!(f.kind(j), Kind::Variable | Kind::Ident);
            let next = f.next_effective(i + 1).filter(is_name);
            let prev = f.prev_effective(i).filter(|j| is_name(j) || f.is(*j, b"]"));
            let message = if let Some(next) = next {
                if f.next_non_space(i + 1) == Some(next) {
                    continue;
                }
                let operand = text(f, next);
                format!(
                    "Expected no spaces between the {name} operator and {operand}; comment found"
                )
            } else if let Some(prev) = prev.filter(|&prev| f.prev_non_space(i) != Some(prev)) {
                let operand = text(f, prev);
                format!(
                    "Expected no spaces between {operand} and the {name} operator; comment found"
                )
            } else {
                continue;
            };
            report.add(i, code, message);
        }
        report.into_errors()
    }
}

fn starts_name(s: &Stream, i: usize) -> bool {
    matches!(s.kind(i), Kind::Variable | Kind::Ident)
        || s.is_punct(Some(i), b"\\") && i + 1 < s.len() && s.kind(i + 1) == Kind::Ident
}

fn ends_operand(s: &Stream, i: usize) -> bool {
    matches!(s.kind(i), Kind::Variable | Kind::Ident) || s.is_punct(Some(i), b"]")
}
