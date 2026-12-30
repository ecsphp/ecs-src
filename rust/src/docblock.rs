//! A doc comment split into its lines, for rules that edit them.

use crate::stream::Stream;
use crate::text::trim_space;
use crate::token::Kind;

pub struct DocLine {
    /// Indentation and "*", with the space after it.
    prefix: Vec<u8>,
    pub content: Vec<u8>,
    /// Nothing but the "*" and blanks from the start; these stay as written.
    is_empty_as_written: bool,
}

impl DocLine {
    /// A line whose "*" and the space after it are left out.
    pub fn new(content: &[u8]) -> Self {
        Self {
            prefix: Vec::new(),
            content: content.to_vec(),
            is_empty_as_written: content.is_empty(),
        }
    }

    pub fn is_blank(&self) -> bool {
        trim_space(&self.content).is_empty()
    }

    /// The line is the tag, like "@access", alone or followed by a non-word byte.
    pub fn has_tag(&self, tag: &[u8]) -> bool {
        let start = self.content.iter().take_while(|&&c| c == b' ').count();
        self.content[start..].strip_prefix(tag).is_some_and(|rest| {
            !rest
                .first()
                .is_some_and(|&c| c == b'_' || c.is_ascii_alphanumeric())
        })
    }
}

pub struct Docblock {
    open: Vec<u8>,
    pub lines: Vec<DocLine>,
    close: Vec<u8>,
    single_line: bool,
}

impl Docblock {
    pub fn parse(v: &[u8]) -> Option<Self> {
        if !v.starts_with(b"/**") || !v.ends_with(b"*/") || v.len() < 5 {
            return None;
        }
        let parts: Vec<&[u8]> = v.split(|&c| c == b'\n').collect();
        if let [line] = parts[..] {
            let body = &line[3..line.len() - 2];
            let content = trim_space(body).to_vec();
            let start = body.len() - body.trim_ascii_start().len();
            return Some(Self {
                open: line[..3 + start].to_vec(),
                close: line[3 + start + content.len()..].to_vec(),
                lines: vec![DocLine {
                    prefix: Vec::new(),
                    content,
                    is_empty_as_written: false,
                }],
                single_line: true,
            });
        }
        let [open, inner @ .., close] = &parts[..] else {
            return None;
        };
        if inner.is_empty() {
            return None;
        }
        let lines = inner
            .iter()
            .map(|line| {
                let star = line.iter().position(|&c| c == b'*')?;
                let end = star + 1 + usize::from(line.get(star + 1) == Some(&b' '));
                Some(DocLine {
                    prefix: line[..end].to_vec(),
                    content: line[end..].to_vec(),
                    is_empty_as_written: line[end..].is_empty(),
                })
            })
            .collect::<Option<_>>()?;
        Some(Self {
            open: open.to_vec(),
            lines,
            close: close.to_vec(),
            single_line: false,
        })
    }

    /// Text follows "/**" on the first line.
    pub fn opening_has_content(&self) -> bool {
        !trim_space(self.open.strip_prefix(b"/**").unwrap_or(&self.open)).is_empty()
    }

    /// "/** @tag" on the first of several lines.
    pub fn opens_with_tag(&self) -> bool {
        trim_space(self.open.strip_prefix(b"/**").unwrap_or(&self.open)).starts_with(b"@")
    }

    /// The line as written; the closing line comes after the last one.
    pub fn raw_line(&self, i: usize) -> Option<Vec<u8>> {
        match self.lines.get(i) {
            Some(line) => Some([line.prefix.as_slice(), &line.content].concat()),
            None => (i == self.lines.len() && !self.single_line).then(|| self.close.clone()),
        }
    }

    /// "/** ... */" on one line.
    pub fn is_single_line(&self) -> bool {
        self.single_line
    }

    /// Moves the "*" of each line, and the closing, one column past indent.
    pub fn reindent(&mut self, indent: &[u8]) -> bool {
        let mut changed = false;
        for line in &mut self.lines {
            let star = line.prefix.iter().position(|&c| c == b'*').unwrap_or(0);
            let prefix = [indent, b" ", &line.prefix[star..]].concat();
            changed |= prefix != line.prefix;
            line.prefix = prefix;
        }
        if trim_space(&self.close) == b"*/" {
            let close = [indent, b" */"].concat();
            changed |= close != self.close;
            self.close = close;
        }
        changed
    }

    pub fn render(&self) -> Vec<u8> {
        if self.single_line {
            return match self.lines.first() {
                Some(line) if !line.content.is_empty() => {
                    [&self.open, line.content.as_slice(), &self.close].concat()
                }
                _ => b"/** */".to_vec(),
            };
        }
        let mut out = self.open.clone();
        for line in &self.lines {
            out.push(b'\n');
            if line.content.is_empty() && !line.is_empty_as_written {
                let end = line
                    .prefix
                    .iter()
                    .rposition(|&c| c != b' ')
                    .map_or(0, |p| p + 1);
                out.extend_from_slice(&line.prefix[..end]);
            } else {
                out.extend_from_slice(&line.prefix);
                out.extend_from_slice(&line.content);
            }
        }
        out.push(b'\n');
        out.extend_from_slice(&self.close);
        out
    }
}

/// Runs edit over each doc comment and writes back those it reports changed. One
/// on a single line goes away with its last content.
pub fn edit_docblocks(s: &mut Stream, edit: impl Fn(&mut Docblock) -> bool) -> bool {
    let mut changed = false;
    let mut has_removed = false;
    for i in 0..s.len() {
        if s.kind(i) != Kind::DocComment {
            continue;
        }
        if let Some(mut doc) = Docblock::parse(&s.at(i).value)
            && edit(&mut doc)
        {
            if doc.is_single_line() && doc.lines.is_empty() {
                s.clear_and_merge_space(i);
                has_removed = true;
            } else {
                s.set_value(i, doc.render());
            }
            changed = true;
        }
    }
    if has_removed {
        s.clear_empty_tokens();
    }
    changed
}

/// Removes the doc lines that drop matches.
pub fn remove_doc_lines(s: &mut Stream, drop: impl Fn(&DocLine) -> bool) -> bool {
    edit_docblocks(s, |doc| {
        let before = doc.lines.len();
        doc.lines.retain(|line| !drop(line));
        doc.lines.len() != before
    })
}
