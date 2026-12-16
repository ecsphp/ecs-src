use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::skip;
use crate::text::is_space;
use crate::token::{Kind, Token};

/// Makes "/*" with tags a doc comment when it has blank "*" lines, and removes these.
pub struct MergeDocBlockStart;

impl Fixer for MergeDocBlockStart {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\MergeDocBlockStartFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/MergeDocBlockStartFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) == Kind::Comment
                && let Some(v) = merged(&s.at(i).value)
            {
                s.set(i, Token::new(Kind::DocComment, v));
                changed = true;
            }
        }
        changed
    }
}

fn merged(v: &[u8]) -> Option<Vec<u8>> {
    if !v.starts_with(b"/*") || v.starts_with(b"/**") {
        return None;
    }
    let after_star = |line: &[u8]| {
        let star = skip(line, 0, is_space);
        let is_star = line.get(star) == Some(&b'*');
        is_star.then(|| skip(line, star + 1, is_space))
    };
    let lines: Vec<&[u8]> = v.split(|&c| c == b'\n').collect();
    let has_tag = |line: &&[u8]| after_star(line).is_some_and(|at| line.get(at) == Some(&b'@'));
    if !lines[1..].iter().any(has_tag) {
        return None;
    }
    let mut kept = vec![lines[0]];
    let is_blank = |line: &[u8]| after_star(line) == Some(line.len());
    kept.extend(lines[1..].iter().filter(|line| !is_blank(line)));
    if kept.len() == lines.len() {
        return None;
    }
    Some([b"/*", &kept.join(&b"\n"[..])[1..]].concat())
}
