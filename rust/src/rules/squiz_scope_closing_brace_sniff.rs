use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::{PhpcsFile, fix_phpcs_file};
use crate::phpcs_scope::{PhpcsScopes, opens_scope};
use crate::stream::Stream;
use crate::text::trim_space;
use crate::token::Kind;

/// Puts the end of a scope on its own line, in the column of the first text on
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

    fn fix(&self, s: &mut Stream) -> bool {
        fix_phpcs_file(s, |file| {
            let map = PhpcsScopes::new(file);
            for i in 0..file.toks.len() {
                if opens_scope(map.codes[i]) {
                    align_end(file, &map, i);
                }
            }
        })
    }
}

fn align_end(file: &mut PhpcsFile, map: &PhpcsScopes, i: usize) {
    let scope = map.scopes[i];
    let (Some(open), Some(close)) = (scope.opener, scope.closer) else {
        return;
    };
    let mut first = first_on_line(file, map, i);
    // a string over several lines
    while first > 0 && is_plain_string(file, first) && is_plain_string(file, first - 1) {
        first = first_on_line(file, map, first - 1);
    }
    let expected = file.toks[first].column;

    let is_blank = |j: usize| matches!(map.codes[j], "inline_html" | "whitespace" | "open_tag");
    let last = (open..close).rev().find(|&j| !is_blank(j)).unwrap_or(0);
    if file.toks[last].line == file.toks[close].line {
        file.prepend(close, file.eol);
        return;
    }
    let start = (1..=close)
        .rev()
        .find(|&j| file.toks[j].column <= 1)
        .unwrap_or(0);
    if map.codes[start] == "inline_html" && !trim_space(&file.toks[start].content).is_empty() {
        file.prepend(start + 1, file.eol);
        return;
    }

    let first = first_on_line(file, map, close);
    let column = file.toks[first].column;
    if matches!(map.codes[i], "default" | "case") {
        return;
    }
    if column < expected {
        file.prepend(first, &vec![b' '; expected - column]);
    } else if column > expected && first > 0 {
        let indent = file.fixed_text(first - 1);
        let kept = indent.len().saturating_sub(column - expected);
        file.replace(first - 1, indent[..kept].to_vec());
    }
}

/// The first token on the line of i that is neither whitespace nor inline HTML.
fn first_on_line(file: &PhpcsFile, map: &PhpcsScopes, i: usize) -> usize {
    let line = file.toks[i].line;
    (0..=i)
        .rev()
        .take_while(|&j| file.toks[j].line == line)
        .filter(|&j| !matches!(map.codes[j], "whitespace" | "inline_html"))
        .last()
        .unwrap_or(0)
}

/// The token is a T_CONSTANT_ENCAPSED_STRING.
fn is_plain_string(file: &PhpcsFile, i: usize) -> bool {
    let t = &file.toks[i];
    t.kind == Kind::String && !t.heredoc && !t.interpolated
}
