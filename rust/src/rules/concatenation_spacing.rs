use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::spaces;
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::sniff_options::{flag, size};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space around ".": "$a . 'b'" -> "$a.'b'".
#[derive(Clone, Copy, Default)]
pub struct ConcatenationSpacing {
    pub spacing: usize,
    pub ignore_newlines: bool,
}

impl Fixer for ConcatenationSpacing {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\ConcatenationSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Strings/ConcatenationSpacingSniff.php")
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
        fix_tokens(s, |f, i| f.is(i, b"."), |f, i| self.process(f, i))
    }
}

impl ConcatenationSpacing {
    fn process(&self, f: &PhpcsFixer, i: usize) {
        // live coding: PHP_CodeSniffer needs two tokens after the operator
        if i < 2 || i + 2 >= f.len() {
            return;
        }
        let follows_heredoc = f.prev_effective(i).is_some_and(|p| f.toks[p].heredoc);

        // the width of the space, None when the operand is on another line
        let side = |space: usize, operand: usize| {
            if !f.is_space(space) {
                return Some(0);
            }
            (f.line(operand) == f.line(i)).then(|| f.length(space))
        };
        let is_fine = |n: Option<usize>| n.map_or(self.ignore_newlines, |n| n == self.spacing);
        let (before, after) = (side(i - 1, i - 2), side(i + 1, i + 2));
        if (follows_heredoc || is_fine(before)) && is_fine(after) {
            return;
        }

        let padding = spaces(self.spacing);
        // with no space left, a number would join the operator: "1 . 2" -> "(1).(2)"
        let pad = |space: usize, operand: usize, anchor: usize| {
            if !f.is_space(space) {
                if self.spacing > 0 {
                    f.append(anchor, &padding);
                }
                return;
            }
            f.changeset(|| {
                f.replace(space, padding.clone());
                if self.spacing == 0 && f.kind(operand) == Kind::Number {
                    f.replace(operand, [b"(", f.content(operand), b")"].concat());
                }
            });
        };
        if !follows_heredoc && (before.is_some() || !self.ignore_newlines) {
            pad(i - 1, i - 2, i - 1);
        }
        if after.is_some() || !self.ignore_newlines {
            pad(i + 1, i + 2, i);
        }
    }
}
