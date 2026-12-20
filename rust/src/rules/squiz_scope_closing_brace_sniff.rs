use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::{PhpcsFile, spaces, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_scope::opens_scope;
use crate::stream::Stream;

/// Puts the end of a body on its own line, in the column of the first text on
/// the line that opens it.
pub struct SquizScopeClosingBraceSniff;

impl Fixer for SquizScopeClosingBraceSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\ScopeClosingBraceSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/ScopeClosingBraceSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(s, |f, i| opens_scope(f.scopes().codes[i]), align_end)
    }
}

fn align_end(f: &PhpcsFixer, i: usize) {
    let codes = &f.scopes().codes;
    let scope = f.scopes().scopes[i];
    let (Some(open), Some(close)) = (scope.opener, scope.closer) else {
        return;
    };
    let mut first = first_on_line(f, i);
    // a string over several lines
    while first > 0 && f.is_constant_string(first) && f.is_constant_string(first - 1) {
        first = first_on_line(f, first - 1);
    }
    let expected = f.column(first);

    let is_blank = |j: usize| matches!(codes[j], "inline_html" | "whitespace" | "open_tag");
    let last = (open..close).rev().find(|&j| !is_blank(j)).unwrap_or(0);
    if f.line(last) == f.line(close) {
        f.prepend(close, f.eol);
        return;
    }
    let start = f.first_on_line(close);
    if codes[start] == "inline_html" && !trim(f.content(start)).is_empty() {
        f.prepend(start + 1, f.eol);
        return;
    }

    let first = first_on_line(f, close);
    let column = f.column(first);
    if matches!(codes[i], "default" | "case") {
        return;
    }
    if column < expected {
        f.prepend(first, &spaces(expected - column));
    } else if column > expected && first > 0 {
        let mut indent = f.text(first - 1);
        indent.truncate(indent.len().saturating_sub(column - expected));
        f.replace(first - 1, indent);
    }
}

/// The first token on the line of i that is neither whitespace nor HTML.
fn first_on_line(f: &PhpcsFile, i: usize) -> usize {
    (f.first_on_line(i)..=i)
        .find(|&j| !matches!(f.scopes().codes[j], "whitespace" | "inline_html"))
        .unwrap_or(0)
}
