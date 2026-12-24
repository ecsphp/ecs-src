use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Part};

use super::multiline_string_to_heredoc::chunks;

/// Indents a heredoc one level deeper than the line it starts on, or with
/// indentation "same_as_start" like that line.
#[derive(Clone, Copy, Default)]
pub struct HeredocIndentation {
    pub same_as_start: bool,
}

impl Fixer for HeredocIndentation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\HeredocIndentationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/HeredocIndentationFixer.php")
    }

    fn priority(&self) -> i32 {
        -26
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::String)
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(indentation) = options.get("indentation").and_then(Value::as_str) {
            f.same_as_start = indentation == "same_as_start";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len())
            .rev()
            .filter(|&i| s.at(i).starts_heredoc())
            .collect::<Vec<_>>()
        {
            let chunks = match s.at(i).part {
                Part::Whole => Some(vec![i]),
                _ => chunks(s, i),
            };
            changed |= chunks.is_some_and(|chunks| indent(s, &chunks, self.same_as_start));
        }
        changed
    }
}

/// Indents the heredoc in the chunks, which has code between them.
fn indent(s: &mut Stream, chunks: &[usize], same_as_start: bool) -> bool {
    let (Some(&first), Some(&last)) = (chunks.first(), chunks.last()) else {
        return false;
    };
    let mut new = s.detect_indent(first);
    if !same_as_start {
        new.extend_from_slice(s.indent().as_bytes());
    }
    // PHP rejects a mix of tabs and spaces
    if new.contains(&b'\t') && new.contains(&b' ') {
        return false;
    }
    let is_break = |c: &u8| matches!(c, b'\n' | b'\r');
    let Some(body) = first_line_len(&s.at(first).value) else {
        return false;
    };
    let tail = &s.at(last).value;
    let Some(closing) = tail.iter().rposition(is_break).map(|br| br + 1) else {
        return false;
    };
    let marker = tail[closing..].trim_ascii_start().to_vec();
    if marker.is_empty() {
        return false;
    }
    let old = tail[closing..tail.len() - marker.len()].to_vec();

    let mut changed = false;
    for i in first..=last {
        if !chunks.contains(&i) && s.kind(i) != Kind::Whitespace {
            continue;
        }
        let v = &s.at(i).value;
        let start = if i == first { body } else { 0 };
        let end = if i == last { closing } else { v.len() };
        let mut out = v[..start].to_vec();
        if first != last || start < end {
            let lines = Lines {
                is_body_start: i == first,
                is_body_end: i == last,
            };
            out.extend(lines.reindent(&v[start..end], &old, &new));
        }
        if i == last {
            out.extend([new.as_slice(), &marker].concat());
        }
        if out != *v {
            s.set_value(i, out);
            changed = true;
        }
    }
    changed
}

/// Length of the first line with its line break.
fn first_line_len(v: &[u8]) -> Option<usize> {
    let len = v.iter().position(|c| matches!(c, b'\n' | b'\r'))?;
    Some(len + 1 + usize::from(v[len..].starts_with(b"\r\n")))
}

/// Where in the body of the heredoc the text of a token is.
struct Lines {
    is_body_start: bool,
    is_body_end: bool,
}

impl Lines {
    fn reindent(&self, mut text: &[u8], old: &[u8], new: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(text.len());
        let mut is_first = true;
        loop {
            let len = first_line_len(text);
            let line = &text[..len.unwrap_or(text.len())];
            if is_first && !self.is_body_start {
                out.extend_from_slice(line);
            } else if let Some(rest) = line.strip_prefix(old) {
                let is_blank =
                    matches!(rest.first(), Some(b'\n' | b'\r')) && !(is_first && !old.is_empty());
                let is_end = len.is_none() && self.is_body_end && rest.is_empty();
                if !is_blank && !is_end {
                    out.extend_from_slice(new);
                    out.extend_from_slice(rest);
                } else {
                    out.extend_from_slice(line);
                }
            } else {
                // only a blank line can have less indentation
                let blanks = line.iter().take_while(|c| matches!(c, b' ' | b'\t'));
                out.extend_from_slice(&line[blanks.count()..]);
            }
            let Some(len) = len else {
                return out;
            };
            text = &text[len..];
            is_first = false;
        }
    }
}
