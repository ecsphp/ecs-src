use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report, text};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the space between a label and its colon: "end :" -> "end:".
pub struct GotoTargetSpacingSniff;

impl Fixer for GotoTargetSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\GotoTargetSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/WhiteSpace/GotoTargetSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i + 2 < s.len() {
            if s.kind(i + 1) == Kind::Whitespace && s.is_punct(Some(i + 2), b":") && is_label(s, i)
            {
                s.remove_at(i + 1);
                changed = true;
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
        for i in 0..f.len() {
            let colon = f.next_effective(i + 1).filter(|&colon| f.is(colon, b":"));
            if colon.is_some() && colon != f.next_non_space(i + 1) && is_goto_label(f, i) {
                let name = text(f, i);
                let message = format!(
                    "There should be no space between goto label \"{name}\" and the colon following it. Found: comment"
                );
                report.add(i, "CommentFound", message);
            }
        }
        report.into_errors()
    }
}

/// Like is_label.
fn is_goto_label(f: &PhpcsFile, i: usize) -> bool {
    if f.kind(i) != Kind::Ident || f.is_any(f.prev_effective(i), &[b"(", b",", b"::"]) {
        return false;
    }
    let starts = |j: usize| {
        f.kind(j) == Kind::OpenTag && !f.orig(j).starts_with(b"<?=") || f.is_any(j, &[b";", b"{"])
    };
    let ends = |j: usize| f.is_any(j, &[b"::", b"?"]) || f.is_any_keyword(j, &[b"case", b"enum"]);
    f.prev(i, |j| starts(j) || ends(j)).is_some_and(starts)
}

fn is_label(s: &Stream, i: usize) -> bool {
    if s.kind(i) != Kind::Ident || s.is_any_punct(s.prev_meaningful(i), &[b"(", b",", b"::"]) {
        return false;
    }
    for j in (0..i).rev() {
        if s.kind(j) == Kind::OpenTag && !s.at(j).value.starts_with(b"<?=")
            || s.is_any_punct(Some(j), &[b";", b"{"])
        {
            return true;
        }
        if s.is_any_punct(Some(j), &[b"::", b"?"]) || s.is_any_keyword(Some(j), &[b"case", b"enum"])
        {
            return false;
        }
    }
    false
}
