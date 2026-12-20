use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::stream::Stream;

/// Removes the space inside of the parentheses of a control structure.
pub struct Psr2ControlStructureSpacingSniff;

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

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for i in 0..f.len() {
                if let Some((open, close)) = condition(f, i) {
                    trim_condition(f, open, close);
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
    let next = f.next_non_space(open + 1).unwrap_or(close);
    if next > open + 1 && !f.is_empty(next) {
        f.clear(open + 1);
    }
    let prev = f.prev_non_space(close).unwrap_or(open);
    if prev + 1 < close && f.line(prev) == f.line(close) {
        f.clear(close - 1);
    }
}
