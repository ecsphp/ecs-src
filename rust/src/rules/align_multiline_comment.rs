use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Aligns the "*" of each docblock line one column past its "/**".
pub struct AlignMultilineComment;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 1..s.len() {
            if s.kind(i) != Kind::DocComment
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
