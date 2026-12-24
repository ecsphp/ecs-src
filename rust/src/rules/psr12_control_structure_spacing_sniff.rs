use super::psr2_control_structure_spacing_sniff::{condition, trim_condition};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::spaces;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_functions::INDENT;
use crate::sniff_options::size;
use crate::stream::Stream;
use crate::token::Kind;

/// Like Psr2ControlStructureSpacingSniff, and puts each line of a condition over
/// several lines, and the ")", on a line of its own with its indent.
#[derive(Clone, Copy)]
pub struct Psr12ControlStructureSpacingSniff {
    pub indent: usize,
}

impl Default for Psr12ControlStructureSpacingSniff {
    fn default() -> Self {
        Self {
            indent: INDENT,
        }
    }
}

impl Fixer for Psr12ControlStructureSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\ControlStructures\ControlStructureSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/ControlStructures/ControlStructureSpacingSniff.php"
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
            indent: size(options, "indent", self.indent),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for i in 0..f.len() {
                match condition(f, i) {
                    Some((open, close)) if f.line(open) == f.line(close) => {
                        trim_condition(f, open, close);
                    }
                    Some((open, close)) => lay_out(f, i, open, close, self.indent),
                    None => {}
                }
            }
        })
    }
}

fn lay_out(f: &PhpcsFixer, keyword: usize, open: usize, close: usize, indent: usize) {
    let first = f.next_non_space(open + 1).unwrap_or(close);
    if first == close {
        return;
    }
    if f.line(first) != f.line(open) + 1 {
        f.changeset(|| {
            if f.line(first) > f.line(open) {
                for i in (open + 1..first).take_while(|&i| f.line(i) != f.line(first)) {
                    f.clear(i);
                }
            }
            f.append(open, f.eol);
        });
    }

    let base = f.column(f.first_text_on_line(keyword)) - 1;
    for i in (open..close).take_while(|&i| f.column(i) != 1 || i + 1 != close) {
        let is_line = f.column(i) == 1 && f.line(i + 1) == f.line(i);
        let kind = f.kind(i);
        if !is_line
            || matches!(
                kind,
                Kind::Comment | Kind::DocComment | Kind::String | Kind::InlineHtml
            )
        {
            continue;
        }
        let found = if f.is_space(i) { f.length(i) } else { 0 };
        if found >= base + indent {
            continue;
        }
        if found == 0 {
            f.prepend(i, &spaces(base + indent));
        } else {
            f.replace(i, spaces(base + indent));
        }
    }

    let last = f.prev_non_space(close).unwrap_or(open);
    if f.line(close) == f.line(last) {
        f.prepend(close, f.eol);
        return;
    }
    if f.line(close) != f.line(last) + 1 {
        f.changeset(|| {
            for i in (last + 1..close).filter(|&i| f.line(i) != f.line(last)) {
                if f.line(i) == f.line(close) {
                    break;
                }
                f.clear(i);
            }
        });
    }
    let found = f.column(close) - 1;
    if found == 0 && base > 0 {
        f.prepend(close, &spaces(base));
    } else if found != base {
        f.replace(close - 1, spaces(base));
    }
}
