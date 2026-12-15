use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Ensures one blank line after the last import of a block.
pub struct SingleLineAfterImports;

impl Fixer for SingleLineAfterImports {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Import\SingleLineAfterImportsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Import/SingleLineAfterImportsFixer.php")
    }

    fn priority(&self) -> i32 {
        -11
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if !s.is_keyword(Some(i), b"use")
                || s.is_punct(s.next_non_whitespace(i), b"(")
                || s.in_class_like_body(i)
            {
                continue;
            }
            let Some(semicolon) = (i + 1..s.len()).find(|&k| s.is_punct(Some(k), b";")) else {
                continue;
            };
            let next = s.next_non_whitespace(semicolon);
            // comments between two imports do not end the block
            if next.is_none()
                || s.is_punct(next, b"}")
                || s.is_keyword(s.next_meaningful(semicolon), b"use")
            {
                continue;
            }
            let space = s.at(semicolon + 1);
            if space.kind != Kind::Whitespace
                || !space.has_newline()
                || space.value.iter().filter(|&&c| c == b'\n').count() == 2
            {
                continue;
            }
            // the code after keeps the import's level in a braced namespace
            let want = [b"\n\n", indent_before(s, i)].concat();
            if space.value != want {
                s.set_value(semicolon + 1, want);
                changed = true;
            }
        }
        changed
    }
}

fn indent_before(s: &Stream, i: usize) -> &[u8] {
    if i == 0 || s.kind(i - 1) != Kind::Whitespace {
        return b"";
    }
    let v = &s.at(i - 1).value;
    v.iter()
        .rposition(|&c| c == b'\n')
        .map_or(b"", |p| &v[p + 1..])
}
