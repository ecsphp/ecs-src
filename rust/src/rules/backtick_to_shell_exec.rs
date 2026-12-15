use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part, Token};

/// Replaces backticks with shell_exec(): "`ls $dir`" -> "shell_exec("ls $dir")".
pub struct BacktickToShellExec;

impl Fixer for BacktickToShellExec {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Alias\BacktickToShellExecFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Alias/BacktickToShellExecFixer.php")
    }

    fn priority(&self) -> i32 {
        17
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut literals = Vec::new();
        let mut i = 0;
        while i < s.len() {
            if s.at(i).is_shell_exec()
                && s.at(i).opens_string()
                && let Some(end) = literal_end(s, i)
            {
                literals.push((i, end));
                i = end;
            }
            i += 1;
        }
        let mut changed = false;
        for (start, end) in literals.into_iter().rev() {
            if !is_convertible(s, start, end) {
                continue;
            }
            let is_lone_variable = end == start + 2
                && s.at(start).value == b"`"
                && s.at(end).value == b"`"
                && s.kind(start + 1) == Kind::Variable;
            let argument = if is_lone_variable {
                s.at(start + 1).value.clone()
            } else {
                let values: Vec<&[u8]> = s.tokens()[start..=end]
                    .iter()
                    .map(|t| t.value.as_slice())
                    .collect();
                let mut argument = values.concat();
                let last = argument.len() - 1;
                (argument[0], argument[last]) = (b'"', b'"');
                argument
            };
            let call = vec![
                Token::new(Kind::Ident, b"shell_exec"),
                Token::new(Kind::Punct, b"("),
                Token::new(Kind::String, argument),
                Token::new(Kind::Punct, b")"),
            ];
            s.replace_range(start, end, call);
            changed = true;
        }
        if changed {
            // splits the new argument into its tokens
            *s = Stream::from_source(&s.render());
        }
        changed
    }
}

/// The last token of the string literal that starts at i.
fn literal_end(s: &Stream, i: usize) -> Option<usize> {
    let mut depth = 0;
    (i..s.len()).find(|&j| {
        match s.at(j).part {
            Part::Head if s.kind(j) == Kind::String => depth += 1,
            Part::Tail => depth -= 1,
            _ => {}
        }
        depth == 0
    })
}

/// A quote or backtick in the command would need escaping.
fn is_convertible(s: &Stream, start: usize, end: usize) -> bool {
    (start..=end)
        .filter(|&j| s.kind(j) == Kind::String)
        .all(|j| {
            let is_outer = j == start || j == end;
            let t = s.at(j);
            (is_outer || !t.is_shell_exec())
                && !literal_text(t, is_outer)
                    .iter()
                    .any(|c| matches!(c, b'`' | b'"' | b'\''))
        })
}

/// The text of t without its delimiters; empty for a plain string in "{$...}".
fn literal_text(t: &Token, is_outer: bool) -> &[u8] {
    let mut v = t.value.as_slice();
    if t.is_literal() && !is_outer && !t.starts_heredoc() {
        return b"";
    }
    if t.opens_string() {
        let is_heredoc = t.starts_heredoc();
        let start = v.iter().position(|&c| {
            if is_heredoc {
                c == b'\n'
            } else {
                matches!(c, b'"' | b'`')
            }
        });
        v = &v[start.map_or(0, |p| p + 1)..];
    }
    if t.closes_string() && !t.ends_heredoc() && !v.is_empty() {
        v = &v[..v.len() - 1];
    }
    v
}
