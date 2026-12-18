use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{edit_tagged_comments, find_tag, skip_space};
use crate::text::is_space;
use crate::token::Kind;

/// Writes the @var comment above a variable on one line.
pub struct SingleLineInlineVarDocBlock;

impl Fixer for SingleLineInlineVarDocBlock {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Commenting\SingleLineInlineVarDocBlockFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Commenting/SingleLineInlineVarDocBlockFixer.php")
    }

    fn priority(&self) -> i32 {
        -37
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_tagged_comments(s, |s, i| {
            let v = &s.at(i).value;
            let is_short = v.iter().filter(|&&c| c == b'\n').count() <= 2;
            // joining line comments would be fine, but there is only one line
            (is_short && documents_variable(s, i)).then(|| one_line(v))
        })
    }
}

fn documents_variable(s: &Stream, i: usize) -> bool {
    let Some(next) = s.next_meaningful(i) else {
        return false;
    };
    // "static $a" and "$a = function" are left alone
    let value = s.next_meaningful(next + 2);
    s.kind(next) == Kind::Variable
        && value.is_some()
        && !s.is_any_keyword(value, &[b"static", b"function"])
}

fn one_line(v: &[u8]) -> Vec<u8> {
    let mut v = open_on_star(v).unwrap_or(v.to_vec());
    v.iter_mut()
        .filter(|c| is_space(**c))
        .for_each(|c| *c = b' ');
    v.dedup_by(|a, b| *a == b' ' && *b == b' ');
    let mut out = Vec::new();
    let mut rest = v.as_slice();
    while let Some((&c, after)) = rest.split_first() {
        if let Some(after) = rest.strip_prefix(b"** *") {
            out.extend_from_slice(b"**");
            rest = after;
        } else {
            out.push(c);
            rest = after;
        }
    }
    out
}

/// "/*" and "* @var" on the next line
fn open_on_star(v: &[u8]) -> Option<Vec<u8>> {
    let star = skip_space(v, 2).filter(|_| v.starts_with(b"/*"))?;
    let tag = skip_space(v, star + 1).filter(|_| v.get(star) == Some(&b'*'))?;
    let (start, _) = find_tag(v, tag, &[b"var"])?;
    (start == tag).then(|| [b"/**", &v[star + 1..]].concat())
}
