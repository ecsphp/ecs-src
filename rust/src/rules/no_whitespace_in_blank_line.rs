use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes spaces and tabs from otherwise-empty lines.
pub struct NoWhitespaceInBlankLine;

impl Fixer for NoWhitespaceInBlankLine {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\NoWhitespaceInBlankLineFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/NoWhitespaceInBlankLineFixer.php")
    }

    fn priority(&self) -> i32 {
        -99
    }

    fn fix(&self, s: &mut Stream) -> bool {
        s.fold_tag_space();
        let mut changed = false;
        for i in 1..s.len() {
            if s.kind(i) == Kind::Whitespace {
                changed |= clear_blank_lines(s, i);
            }
        }
        s.unfold_tag_space();
        changed
    }
}

fn clear_blank_lines(s: &mut Stream, i: usize) -> bool {
    let is_last = i + 1 == s.len();
    let before = s.at(i - 1);
    let after_tag = before.kind == Kind::OpenTag;
    let v = s.at(i).value.to_vec();
    let mut lines: Vec<&[u8]> = v
        .split(|&c| c == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
        .collect();
    // the "\r" of the last line has no "\n" after it
    if let Some(last) = lines.last_mut() {
        *last = &v[v.len() - v.iter().rev().take_while(|&&c| c != b'\n').count()..];
    }
    if lines.len() <= 2 && !is_last && !after_tag {
        return false;
    }
    let from = usize::from(!(after_tag && before.value.ends_with(b"\n")));
    let to = lines.len() - usize::from(!is_last);
    for line in lines.iter_mut().take(to).skip(from) {
        if line.iter().all(|c| matches!(c, b' ' | b'\t')) {
            *line = b"";
        }
    }
    let cleared = lines.join(&b'\n');
    if cleared == v {
        return false;
    }
    if cleared.is_empty() {
        s.clear(i);
    } else {
        s.set_value(i, cleared);
    }
    true
}
