use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::{TAB_WIDTH, expand_tabs, has_open_tag};
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_report::{CodingError, Report};
use crate::stream::Stream;
use crate::token::Kind;

/// Indents lines with tabs, and up to three spaces behind them.
pub struct DisallowSpaceIndentSniff;

impl Fixer for DisallowSpaceIndentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowSpaceIndentSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/WhiteSpace/DisallowSpaceIndentSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        has_open_tag(s, true) && fix_tokens(s, |f, i| f.column(i) == 1, indent_with_tabs)
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        let has_tag = (0..f.len()).any(|i| f.kind(i) == Kind::OpenTag);
        let is_closer = |&i: &usize| f.scopes().codes[i] == "end_heredoc";
        for i in (0..f.len()).filter(|_| has_tag).filter(is_closer) {
            let line = f.orig(i);
            let Some(first) = line.iter().position(|&c| c == b' ') else {
                continue;
            };
            let count = |c: u8| line.iter().filter(|&&other| other == c).count();
            // the name of the heredoc counts as indent too
            let wanted = (f.length(i) / TAB_WIDTH, f.length(i) % TAB_WIDTH);
            if (count(b'\t'), count(b' ')) != wanted || line[first..].contains(&b'\t') {
                let message = "Tabs must be used to indent lines; spaces are not allowed";
                report.add(i, "SpacesUsedHeredocCloser", message);
            }
        }
        report.into_errors()
    }
}

fn indent_with_tabs(f: &PhpcsFixer, i: usize) {
    let is_comment = f.kind(i) == Kind::Comment || f.doc(i) == Some(DocPart::Space);
    let is_html = f.kind(i) == Kind::InlineHtml;
    if !is_comment && !is_html && !f.is_space(i) {
        return;
    }
    let line = f.orig(i);
    let end = line.iter().rposition(|c| !matches!(c, b'\r' | b'\n'));
    let (text, line_break) = line.split_at(end.map_or(0, |end| end + 1));
    let start = line.iter().position(|c| !matches!(c, b' ' | b'\t'..=b'\r'));
    let (indent, rest) = match start {
        Some(start) => line.split_at(start),
        None if line_break.is_empty() => (text, line_break),
        None => (text, f.eol),
    };
    let size = if start.is_none() {
        expand_tabs(text, 0).0.len()
    } else {
        let tabs = indent.iter().filter(|&&c| c == b'\t').count();
        indent.len() + tabs * (TAB_WIDTH - 1)
    };
    let spaces = indent.iter().filter(|&&c| c == b' ').count();
    if spaces == 0 || (is_comment && indent == b" ") {
        return;
    }
    let mut wanted = vec![b'\t'; size / TAB_WIDTH];
    wanted.resize(wanted.len() + size % TAB_WIDTH, b' ');
    if wanted != indent {
        f.replace(i, [&wanted, rest].concat());
    }
}
