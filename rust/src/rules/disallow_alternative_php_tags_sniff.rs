use crate::phpcs_file::{PhpcsFile, find};
use crate::phpcs_report::{Report, ReportOnly};
use crate::token::Kind;

/// Reports <script language="php"> tags.
pub struct DisallowAlternativePHPTagsSniff;

impl ReportOnly for DisallowAlternativePHPTagsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\DisallowAlternativePHPTagsSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        for i in (0..f.len()).filter(|&i| f.kind(i) == Kind::InlineHtml) {
            let line = f.orig(i);
            let Some((tag, rest)) = script_tag(line) else {
                continue;
            };
            let dots = if rest.len() > 40 { "..." } else { "" };
            let found = [tag, &rest[..rest.len().min(40)]].concat();
            let found = String::from_utf8_lossy(&found);
            let message = format!(
                "Script style opening tag used; expected \"<?php\" but found \"{found}{dots}\""
            );
            report.add(i, "ScriptOpenTagFound", message);
        }
    }
}

/// The tag and what follows it.
fn script_tag(line: &[u8]) -> Option<(&[u8], &[u8])> {
    let lower = line.to_ascii_lowercase();
    let mut from = 0;
    while let Some(start) = find(&lower[from..], b"<script ").map(|at| from + at) {
        let end = start + find(&lower[start..], b">")? + 1;
        if names_php(&lower[start..end]) {
            return Some((&line[start..end], &line[end..]));
        }
        from = start + 1;
    }
    None
}

fn names_php(mut tag: &[u8]) -> bool {
    const ATTRIBUTE: &[u8] = b"language=";
    while let Some(at) = find(tag, ATTRIBUTE) {
        tag = &tag[at + ATTRIBUTE.len()..];
        let value = match tag {
            [b'\'' | b'"', value @ ..] => value,
            value => value,
        };
        if value.starts_with(b"php") {
            return true;
        }
    }
    false
}
