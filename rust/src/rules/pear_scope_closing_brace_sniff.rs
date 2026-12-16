use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::{PhpcsFile, fix_phpcs_file};
use crate::phpcs_scope::{PhpcsScopes, opens_scope};
use crate::stream::Stream;

const INDENT: isize = 4;

/// Puts the end of a scope on its own line, as far in as the line that opens it.
/// What ends a "case" goes one level further.
pub struct PearScopeClosingBraceSniff;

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

    fn fix(&self, s: &mut Stream) -> bool {
        fix_phpcs_file(s, |file| {
            let mut map = PhpcsScopes::new(file);
            map.map_arrow_functions(file);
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
    if map.scopes[close].condition != Some(i) {
        return;
    }
    let indent = line_indent(file, map, line_start(file, i));
    let expected = if matches!(map.codes[i], "case" | "default") {
        indent + INDENT
    } else {
        indent.max(0)
    };
    let is_blank = |j: usize| match map.codes[j] {
        "whitespace" | "open_tag" => true,
        "inline_html" => trim_start(&file.toks[j].content).is_empty(),
        _ => false,
    };
    let last = (open + 1..close)
        .rev()
        .find(|&j| !is_blank(j))
        .unwrap_or(open);
    if file.toks[last].line == file.toks[close].line {
        file.prepend(close, file.eol);
        return;
    }
    let start = line_start(file, close);
    let indent = line_indent(file, map, start);
    if indent == expected {
        return;
    }
    if indent == 0 {
        file.prepend(start, &vec![b' '; expected.unsigned_abs()]);
    } else {
        // the next pass adds the right one
        let text = trim_start(&file.toks[start].content).to_vec();
        file.replace(start, text);
    }
}

/// The token after the last line break before i.
fn line_start(file: &PhpcsFile, i: usize) -> usize {
    let has_eol = |j: usize| {
        let mut windows = file.toks[j].orig.windows(file.eol.len());
        windows.any(|v| v == file.eol)
    };
    (1..i).rev().find(|&j| has_eol(j)).unwrap_or(0) + 1
}

/// Columns before the first text on the line. One less, so even -1, in inline
/// HTML: PHP_CodeSniffer mixes up offset and column there.
fn line_indent(file: &PhpcsFile, map: &PhpcsScopes, start: usize) -> isize {
    let t = &file.toks[start];
    let next_column = || file.toks[start + 1].column.cast_signed() - 1;
    match map.codes[start] {
        "whitespace" => next_column(),
        "inline_html" => {
            let text = trim_start(&t.content);
            if text.is_empty() {
                next_column()
            } else {
                (t.content.len() - text.len()).cast_signed() - 1
            }
        }
        _ => 0,
    }
}

/// PHP's ltrim().
fn trim_start(v: &[u8]) -> &[u8] {
    let is_text = |c: &u8| !matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'\0' | b'\x0b');
    &v[v.iter().position(is_text).unwrap_or(v.len())..]
}
