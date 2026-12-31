use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::{char_count, expand_tabs, has_open_tag};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report};
use crate::stream::Stream;
use crate::token::Kind;

/// Turns tabs in whitespace, comments and HTML into spaces, with a tab stop of 4.
pub struct DisallowTabIndentSniff;

impl Fixer for DisallowTabIndentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowTabIndentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/WhiteSpace/DisallowTabIndentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !has_open_tag(s, true) {
            return false;
        }
        let mut changed = false;
        // PHP_CodeSniffer lexes the file again after each pass
        while expand_all_tabs(s) {
            s.reload(&s.render());
            changed = true;
        }
        changed
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        let has_tag = (0..f.len()).any(|i| f.kind(i) == Kind::OpenTag);
        let is_closer = |&i: &usize| f.scopes().codes[i] == "end_heredoc";
        for i in (0..f.len()).filter(|_| has_tag).filter(is_closer) {
            if f.orig(i).contains(&b'\t') {
                let message = "Spaces must be used to indent lines; tabs are not allowed";
                report.add(i, "TabsUsedHeredocCloser", message);
            }
        }
        report.into_errors()
    }
}

fn expand_all_tabs(s: &mut Stream) -> bool {
    let mut changed = false;
    let mut col = 0;
    for i in 0..s.len() {
        let t = s.at(i);
        let is_comment = t.kind == Kind::Comment;
        let mut value = Vec::new();
        for line in t.value.split_inclusive(|&c| c == b'\n') {
            let has_tab = line.contains(&b'\t');
            let end = match t.kind {
                Kind::Whitespace
                | Kind::Comment
                | Kind::DocComment
                | Kind::Keyword
                | Kind::InlineHtml
                | Kind::String
                    if has_tab =>
                {
                    let (expanded, end) = expand_tabs(line, col);
                    let keeps = t.kind == Kind::String || (is_comment && is_after_one_space(line));
                    value.extend_from_slice(if keeps { line } else { &expanded });
                    end
                }
                _ => {
                    value.extend_from_slice(line);
                    col + char_count(line)
                }
            };
            col = if line.ends_with(b"\n") { 0 } else { end };
        }
        if value != t.value {
            s.set_value(i, value);
            changed = true;
        }
    }
    changed
}

/// Exactly one space stands before the text of the comment line.
fn is_after_one_space(line: &[u8]) -> bool {
    line.len() > 1 && line[0] == b' ' && !matches!(line[1], b' ' | b'\t'..=b'\r')
}
