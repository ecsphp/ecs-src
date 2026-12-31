use crate::calls::space;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_operators::operators;
use crate::stream::Stream;
use crate::token::Kind;

/// Adds the missing whitespace around operators, also around ".".
pub struct Psr12OperatorSpacingSniff;

impl Fixer for Psr12OperatorSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Operators\OperatorSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Operators/OperatorSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    /// The sniff inherits these options, but does not use them.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        for key in ["ignoreNewlines", "ignoreSpacingBeforeAssignments"] {
            options.get(key);
        }
        Some(Box::new(Self))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in operators(s, true).into_iter().rev() {
            let is_elvis = |question: usize| {
                s.is_punct(Some(question), b"?") && s.is_punct(Some(question + 1), b":")
            };
            let is_open_after =
                i + 1 < s.len() && s.kind(i + 1) != Kind::Whitespace && !is_elvis(i);
            let is_comment_before = i > 0
                && (s.at(i - 1).is_line_comment()
                    || i > 1 && s.kind(i - 1) == Kind::Whitespace && s.at(i - 2).is_line_comment());
            let is_open_before =
                i > 0 && !s.is_phpcs_space(i - 1) && !is_comment_before && !is_elvis(i - 1);
            if is_open_after {
                s.insert_at(i + 1, space());
            }
            if is_open_before {
                s.insert_at(i, space());
            }
            changed |= is_open_after || is_open_before;
        }
        changed
    }
}
