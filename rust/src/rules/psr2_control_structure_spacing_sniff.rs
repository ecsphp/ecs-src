use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, find, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::sniff_options::size;
use crate::stream::Stream;

/// Removes the space inside of the parentheses of a control structure.
#[derive(Clone, Copy, Default)]
pub struct Psr2ControlStructureSpacingSniff {
    pub required_spaces_after_open: usize,
    pub required_spaces_before_close: usize,
}

impl Fixer for Psr2ControlStructureSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\ControlStructures\ControlStructureSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/ControlStructures/ControlStructureSpacingSniff.php"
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
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for i in 0..f.len() {
                if let Some((open, close)) = condition(f, i) {
                    let after_open = self.required_spaces_after_open;
                    space_condition(
                        f,
                        open,
                        close,
                        after_open,
                        self.required_spaces_before_close,
                    );
                }
            }
        })
    }
}

/// The parentheses of the control structure at i.
pub(super) fn condition(f: &PhpcsFile, i: usize) -> Option<(usize, usize)> {
    let structures: &[&[u8]] = &[
        b"if", b"while", b"foreach", b"for", b"switch", b"elseif", b"catch", b"match",
    ];
    if !f.is_any_keyword(i, structures) {
        return None;
    }
    let open = f.next_effective(i + 1).filter(|&open| f.is(open, b"("))?;
    Some((open, f.closer(open)?))
}

pub(super) fn trim_condition(f: &PhpcsFixer, open: usize, close: usize) {
    space_condition(f, open, close, 0, 0);
}

/// Puts the spaces inside of the parentheses.
fn space_condition(
    f: &PhpcsFixer,
    open: usize,
    close: usize,
    after_open: usize,
    before_close: usize,
) {
    if let Some(next) = f.next_non_space(open + 1)
        && !f.is_empty(next)
    {
        let has_space = f.is_space(open + 1);
        let has_break = has_space && find(f.content(open + 1), f.eol).is_some();
        let found = if has_space { f.length(open + 1) } else { 0 };
        if has_break {
            f.clear(open + 1);
        } else if found != after_open {
            if found == 0 {
                f.append(open, &spaces(after_open));
            } else {
                f.replace(open + 1, spaces(after_open));
            }
        }
    }
    let prev = f.prev_non_space(close).unwrap_or(open).max(open);
    if f.line(prev) != f.line(close) {
        return;
    }
    let found = if f.is_space(close - 1) {
        let content = f.content(close - 1);
        let is_break = |c: &u8| f.eol.contains(c);
        content.len() - content.iter().take_while(|c| is_break(c)).count()
    } else {
        0
    };
    if found == before_close {
        return;
    }
    if found == 0 {
        f.prepend(close, &spaces(before_close));
    } else {
        f.replace(close - 1, spaces(before_close));
    }
}
