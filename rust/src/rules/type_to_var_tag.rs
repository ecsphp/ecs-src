use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{ends_word, find, open_doc_comment};
use crate::text::is_space;
use crate::token::{Kind, Token};

/// "@type int" -> "@var int"
pub struct TypeToVarTag;

impl Fixer for TypeToVarTag {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\TypeToVarTagFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/TypeToVarTagFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        let x = s.index();
        x.has_kind(Kind::DocComment) || x.has_kind(Kind::Comment)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if !s.at(i).is_comment() {
                continue;
            }
            let Some(v) = rename_tags(&s.at(i).value) else {
                continue;
            };
            let is_line = s.at(i).is_line_comment();
            let kind = if is_line {
                Kind::Comment
            } else {
                Kind::DocComment
            };
            s.set(i, Token::new(kind, open_doc_comment(&v).unwrap_or(v)));
            changed = true;
        }
        changed
    }
}

fn rename_tags(v: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut done = 0;
    let mut from = 0;
    while let Some(at) = find(v, from, b"@type") {
        from = at + 5;
        if ends_word(v, from) && starts_line(v, at) {
            out.extend_from_slice(&v[done..at]);
            out.extend_from_slice(b"@var");
            done = from;
        }
    }
    out.extend_from_slice(&v[done..]);
    (done > 0).then_some(out)
}

/// Only space and the start of the comment or "*" come before i on its line.
fn starts_line(v: &[u8], i: usize) -> bool {
    let space_start = |end: usize| {
        v[..end]
            .iter()
            .rposition(|&c| !is_space(c))
            .map_or(0, |p| p + 1)
    };
    let has_line_start = |from: usize, to: usize| (from..=to).any(|p| p == 0 || v[p - 1] == b'\n');
    let star_end = space_start(i);
    if has_line_start(star_end, i) {
        return true;
    }
    [&b"/**"[..], b"/*", b"*"].iter().any(|star| {
        v[..star_end].ends_with(star) && {
            let end = star_end - star.len();
            has_line_start(space_start(end), end)
        }
    })
}
