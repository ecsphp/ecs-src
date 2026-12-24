use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::option_values::config_int;
use crate::phpcs_file::{PhpcsFile, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_functions::INDENT;
use crate::stream::Stream;

/// Indents the items of an array over several lines one level deeper than its first
/// line, with the closing bracket below that one.
pub struct ArrayIndentSniff {
    pub indent: usize,
}

impl Default for ArrayIndentSniff {
    fn default() -> Self {
        ArrayIndentSniff { indent: INDENT }
    }
}

impl Fixer for ArrayIndentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Arrays\ArrayIndentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Arrays/ArrayIndentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let indent = config_int(options, "indent", self.indent as i64);
        Some(Box::new(ArrayIndentSniff {
            indent: indent.max(0) as usize,
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(s, spans_lines, |f, i| indent_array(f, i, self.indent))
    }
}

fn spans_lines(f: &PhpcsFile, i: usize) -> bool {
    let brackets = f.array_brackets(i);
    brackets.is_some_and(|(open, close)| f.line(open) != f.line(close))
}

fn indent_array(f: &PhpcsFixer, i: usize, indent: usize) {
    let Some((open, close)) = f.array_brackets(i) else {
        return;
    };
    let Some(prev) = f.prev(i, |j| !f.is_empty(j) && !f.is(j, b"=>")) else {
        return;
    };
    let statement = f.scopes().start_of_statement(f, prev);
    let min = f.column(f.first_text_on_line(statement)) - 1;
    let first = f.first_text_on_line(i);
    let base = f.column(first) - 1;
    if base < min {
        indent_line(f, first, min);
        return;
    }
    for item in items(f, open, close) {
        let prev = f.prev_effective(item).unwrap_or(0);
        if f.line(prev) != f.line(item) {
            indent_line(f, f.first_text_on_line(item), base + indent);
        }
    }
    let last = f.prev_non_space(close).unwrap_or(open);
    if f.line(last) == f.line(close) {
        f.prepend(close, &[f.eol, &spaces(base)].concat());
    } else {
        indent_line(f, close, base);
    }
}

/// Indents the token, which is the first on its line.
fn indent_line(f: &PhpcsFixer, i: usize, indent: usize) {
    let found = f.column(i) - 1;
    if found == 0 && indent > 0 {
        f.prepend(i, &spaces(indent));
    } else if found != indent {
        f.replace(i - 1, spaces(indent));
    }
}

/// The first token of each key, or value without a key.
fn items(f: &PhpcsFile, open: usize, close: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut before = open;
    while let Some(item) = f.next_effective(before + 1).filter(|&i| i < close) {
        out.push(item);
        before = next_separator(f, item, close);
        if f.is(before, b"=>") {
            let value = f.next_effective(before + 1).unwrap_or(close);
            before = next_separator(f, value, close);
        }
    }
    out
}

/// AbstractArraySniff::getNext: the next "," or "=>" of the array itself.
fn next_separator(f: &PhpcsFile, start: usize, close: usize) -> usize {
    let mut i = start;
    while i < close && !f.is_any(i, &[b",", b"=>"]) {
        if f.is_keyword(i, b"fn") {
            let end = f.scope_closer(i).unwrap_or(i + 1);
            i = end.max(i + 1);
            continue;
        }
        i = f.closer(i).unwrap_or(i) + 1;
    }
    i.min(close)
}
