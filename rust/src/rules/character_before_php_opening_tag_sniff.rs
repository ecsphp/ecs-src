use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports text before the first "<?php", other than a byte order mark or a "#!" line.
pub struct CharacterBeforePHPOpeningTagSniff;

impl ReportOnly for CharacterBeforePHPOpeningTagSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\CharacterBeforePHPOpeningTagSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        const ALLOWED: &[&[u8]] = &[b"\xef\xbb\xbf", b"\xfe\xff", b"\xff\xfe", b"#!"];
        let is_open_tag = |i: usize| f.kind(i) == Kind::OpenTag && f.orig(i) != b"<?=";
        let Some(open) = f.next(0, is_open_tag).filter(|&open| open > 0) else {
            return;
        };
        let is_allowed = open == 1
            && f.kind(0) == Kind::InlineHtml
            && ALLOWED.iter().any(|start| f.orig(0).starts_with(start));
        if !is_allowed {
            let message = "The opening PHP tag must be the first content in the file";
            report.add(open, "Found", message);
        }
    }
}
