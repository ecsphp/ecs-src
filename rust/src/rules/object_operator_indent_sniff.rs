use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_functions::INDENT;
use crate::sniff_options::{flag, size};
use crate::stream::Stream;

/// Indents the lines of a chain of calls one level deeper than its first one, and
/// starts them with the "->".
#[derive(Clone, Copy)]
pub struct ObjectOperatorIndentSniff {
    pub indent: usize,
    /// A line can be one level deeper or less deep than the line before it.
    pub multilevel: bool,
}

impl Default for ObjectOperatorIndentSniff {
    fn default() -> Self {
        Self {
            indent: INDENT,
            multilevel: false,
        }
    }
}

impl Fixer for ObjectOperatorIndentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\WhiteSpace\ObjectOperatorIndentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PEAR/Sniffs/WhiteSpace/ObjectOperatorIndentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            indent: size(options, "indent", self.indent),
            multilevel: flag(options, "multilevel", self.multilevel),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(s, is_arrow, |f, i| indent_chain(f, i, self))
    }
}

fn is_arrow(f: &PhpcsFile, i: usize) -> bool {
    f.is_any(i, &[b"->", b"?->"])
}

/// Indents the chain whose first arrow is at i.
fn indent_chain(f: &PhpcsFixer, i: usize, rule: &ObjectOperatorIndentSniff) {
    let scopes = f.scopes();
    let start = scopes.start_of_statement(f, i);
    if (start..i).any(|j| is_arrow(f, j)) {
        return;
    }
    let end = scopes.end_of_statement(f, i);
    let mut arrows: Vec<usize> = (i..end.max(i + 1)).filter(|&j| is_arrow(f, j)).collect();
    if arrows.len() < 2 {
        return;
    }
    if f.line(i) <= f.line(start) {
        arrows.remove(0);
    }
    let first = f.first_on_line(start);
    let base = if f.is_space(first) {
        f.length(first)
    } else {
        0
    };
    let base = base + rule.indent;
    let mut previous = base;
    let conditions = scopes.conditions(i);
    let is_in_chain =
        |j: usize| scopes.paren(j) == scopes.paren(i) && scopes.conditions(j) == conditions;
    for arrow in arrows.into_iter().filter(|&j| is_in_chain(j)) {
        let prev = f.prev_non_space(arrow).filter(|&prev| prev >= i);
        if f.line(prev.unwrap_or(0)) != f.line(arrow) && f.is_space(arrow - 1) {
            let is_indent = f.line(arrow - 1) == f.line(arrow);
            let found = if is_indent {
                f.content(arrow - 1).len()
            } else {
                0
            };
            let (mut min, mut max, mut expected) = (previous, previous, previous);
            if rule.multilevel {
                min = previous.saturating_sub(rule.indent).max(base);
                max = previous + rule.indent;
                expected = found.max(min).min(max);
            }
            if found < min || found > max {
                if found == 0 {
                    f.prepend(arrow, &spaces(expected));
                } else {
                    f.replace(arrow - 1, spaces(expected));
                }
            }
            previous = expected;
        }
        if let Some(next) = f.next_non_space(arrow + 1)
            && f.line(next) != f.line(arrow)
        {
            f.changeset(|| {
                (arrow + 1..next).for_each(|j| f.clear(j));
                f.prepend(arrow, f.eol);
            });
        }
    }
}
