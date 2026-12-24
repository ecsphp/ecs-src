use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, find, ltrim, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_functions::INDENT;
use crate::phpcs_scope::opens_scope;
use crate::sniff_options::size;
use crate::stream::Stream;

/// Puts the end of a body on its own line, indented like the line that opens it,
/// and the end of a "case" one level deeper.
#[derive(Clone, Copy)]
pub struct PearScopeClosingBraceSniff {
    pub indent: usize,
}

impl Default for PearScopeClosingBraceSniff {
    fn default() -> Self {
        Self { indent: INDENT }
    }
}

impl Fixer for PearScopeClosingBraceSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\WhiteSpace\ScopeClosingBraceSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PEAR/Sniffs/WhiteSpace/ScopeClosingBraceSniff.php")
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
        fix_tokens(
            s,
            |f, i| opens_scope(f.scopes().codes[i]),
            |f, i| align_end(f, i, self.indent),
        )
    }
}

fn align_end(f: &PhpcsFixer, i: usize, indent: usize) {
    let codes = &f.scopes().codes;
    let scope = f.scopes().scopes[i];
    let (Some(open), Some(close)) = (scope.opener, scope.closer) else {
        return;
    };
    if f.scopes().scopes[close].condition != Some(i) {
        return;
    }
    let is_blank = |j: usize| match codes[j] {
        "whitespace" | "open_tag" => true,
        "inline_html" => ltrim(f.content(j)).is_empty(),
        _ => false,
    };
    let last = (open + 1..close).rev().find(|&j| !is_blank(j));
    if f.line(last.unwrap_or(open)) == f.line(close) {
        f.prepend(close, f.eol);
        return;
    }
    let start_column = text_column(f, line_start(f, i));
    let expected = if matches!(codes[i], "case" | "default") {
        (start_column + indent).saturating_sub(1)
    } else {
        start_column.saturating_sub(1)
    };
    let start = line_start(f, close);
    let column = text_column(f, start);
    if column == expected + 1 {
        return;
    }
    if column == 1 {
        f.prepend(start, &spaces(expected));
    } else {
        f.replace(start, [&spaces(expected), ltrim(f.content(start))].concat());
    }
}

/// The token after the last line break before i.
fn line_start(f: &PhpcsFile, i: usize) -> usize {
    let has_break = |&j: &usize| find(f.content(j), f.eol).is_some();
    if i == 0 {
        return 0;
    }
    (1..i).rev().find(has_break).unwrap_or(0) + 1
}

/// The column that the text of the line starts in, one less after HTML.
fn text_column(f: &PhpcsFile, start: usize) -> usize {
    let content = f.content(start);
    let text = ltrim(content);
    match f.scopes().codes[start] {
        "whitespace" => f.column(start + 1),
        "inline_html" if text.is_empty() => f.column(start + 1),
        "inline_html" => content.len() - text.len(),
        _ => 1,
    }
}
