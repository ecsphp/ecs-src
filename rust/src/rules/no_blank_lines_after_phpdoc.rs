use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes blank lines between a docblock and the code it documents.
pub struct NoBlankLinesAfterPhpdoc;

impl Fixer for NoBlankLinesAfterPhpdoc {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\NoBlankLinesAfterPhpdocFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/NoBlankLinesAfterPhpdocFixer.php")
    }

    fn priority(&self) -> i32 {
        -20
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len().saturating_sub(1) {
            if s.kind(i) != Kind::DocComment
                || s.kind(i + 1) != Kind::Whitespace
                || keeps_blank_line(s, i)
            {
                continue;
            }
            let v = &s.at(i + 1).value;
            if v.iter().filter(|&&c| c == b'\n').count() < 2 {
                continue;
            }
            let last = v.iter().rposition(|&c| c == b'\n').unwrap_or(0);
            let want = v[last..].to_vec();
            s.set_value(i + 1, want);
            changed = true;
        }
        changed
    }
}

/// The docblock does not document what follows: a comment or a statement.
fn keeps_blank_line(s: &Stream, doc: usize) -> bool {
    let Some(next) = s.next_non_whitespace(doc).map(|n| s.at(n)) else {
        return false;
    };
    next.is_comment()
        || (next.kind == Kind::Keyword
            && matches!(
                next.value.to_ascii_lowercase().as_slice(),
                b"break"
                    | b"continue"
                    | b"declare"
                    | b"goto"
                    | b"include"
                    | b"include_once"
                    | b"namespace"
                    | b"require"
                    | b"require_once"
                    | b"return"
                    | b"throw"
                    | b"use"
            ))
}
