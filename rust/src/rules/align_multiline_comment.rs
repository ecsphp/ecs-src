use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Aligns the "*" of each docblock line one column past its "/**". The
/// comment_type "phpdocs_like" also takes "/*" comments with a "*" on each
/// line, and "all_multiline" every multiline "/*" comment.
#[derive(Clone, Copy, Default)]
pub struct AlignMultilineComment {
    pub comment_type: CommentType,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum CommentType {
    #[default]
    PhpdocsOnly,
    PhpdocsLike,
    AllMultiline,
}

impl Fixer for AlignMultilineComment {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\AlignMultilineCommentFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/AlignMultilineCommentFixer.php")
    }

    fn priority(&self) -> i32 {
        27
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        match options.get("comment_type").and_then(Value::as_str) {
            Some("phpdocs_only") => f.comment_type = CommentType::PhpdocsOnly,
            Some("phpdocs_like") => f.comment_type = CommentType::PhpdocsLike,
            Some("all_multiline") => f.comment_type = CommentType::AllMultiline,
            _ => {}
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 1..s.len() {
            let is_wanted = match s.kind(i) {
                Kind::DocComment => true,
                Kind::Comment => match self.comment_type {
                    CommentType::PhpdocsOnly => false,
                    CommentType::PhpdocsLike => is_doc_like(&s.at(i).value),
                    CommentType::AllMultiline => true,
                },
                _ => false,
            };
            if !is_wanted
                || s.kind(i - 1) != Kind::Whitespace
                || !s.at(i).value.contains(&b'\n')
            {
                continue;
            }
            let space = &s.at(i - 1).value;
            let Some(line_break) = space.iter().rposition(|c| matches!(c, b'\n' | b'\r')) else {
                continue;
            };
            let v = align(&s.at(i).value, &space[line_break + 1..]);
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// Each line after the first starts with "*".
fn is_doc_like(v: &[u8]) -> bool {
    v.split(|&c| c == b'\n').skip(1).all(|line| {
        line.iter()
            .find(|c| !matches!(c, b' ' | b'\t'))
            .is_some_and(|&c| c == b'*')
    })
}

fn align(v: &[u8], indent: &[u8]) -> Vec<u8> {
    let mut lines = v.split(|&c| c == b'\n');
    let mut out = lines.next().unwrap_or_default().to_vec();
    for line in lines {
        let start = line
            .iter()
            .take_while(|c| matches!(c, b' ' | b'\t'))
            .count();
        let end = line.iter().rposition(|&c| c != b'\r').map_or(0, |p| p + 1);
        let text = &line[start.min(end)..end];
        out.push(b'\n');
        out.extend_from_slice(indent);
        out.extend_from_slice(match text.first() {
            Some(b'*') => b" ",
            Some(_) => b" * ",
            None => b" *",
        });
        out.extend_from_slice(text);
        if line.ends_with(b"\r") {
            out.push(b'\r');
        }
    }
    out
}
