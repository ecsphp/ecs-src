use super::opening_function_brace_kernighan_ritchie_sniff::shares_line;
use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::{after_last_break, function_body};
use crate::phpcs::{column, expand_tabs, line_end};
use crate::signatures::is_closure;
use crate::statements::{breaks_between, line_start};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts the "{" of a function or method on its own line, below the function.
pub struct OpeningFunctionBraceBsdAllmanSniff;

impl Fixer for OpeningFunctionBraceBsdAllmanSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceBsdAllmanSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Functions/OpeningFunctionBraceBsdAllmanSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let eol = line_end(s);
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if let Some((open, _)) = function_body(s, i).filter(|_| !is_closure(s, i)) {
                changed |= fix_brace(s, i, open, eol);
            }
            i += 1;
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn fix_brace(s: &mut Stream, function: usize, open: usize, eol: &[u8]) -> bool {
    let breaks_after = shares_line(s, open, false);
    let Some(last) = s.prev_meaningful(open) else {
        return false;
    };
    if breaks_after {
        s.insert_at(open + 1, Token::new(Kind::Whitespace, eol));
    }
    let breaks = breaks_between(s, last, open);
    let has_space = s.kind(open - 1) == Kind::Whitespace;
    if breaks > 1 && s.prev_non_whitespace(open) != Some(last) {
        return breaks_after;
    }
    let line = line_start(s, function);
    let blanks = line
        .iter()
        .take_while(|c| matches!(c, b' ' | b'\t'))
        .count();
    let indent = vec![b' '; expand_tabs(&line[..blanks], 0).1];
    if breaks == 1 {
        if column(s, open) == indent.len() || !has_space || !s.at(open - 1).has_newline() {
            return breaks_after;
        }
        let v = &s.at(open - 1).value;
        let kept = v[..v.len() - after_last_break(v).len()].to_vec();
        s.set_value(open - 1, [kept, indent].concat());
        return true;
    }
    let found = if breaks == 0 || column(s, open) != indent.len() {
        indent
    } else {
        after_last_break(&s.at(open - 1).value).to_vec()
    };
    let space = Token::new(Kind::Whitespace, [eol, &found].concat());
    if has_space {
        s.set(open - 1, space);
    } else {
        s.insert_at(open, space);
    }
    true
}
