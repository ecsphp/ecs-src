use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes blank lines right after the opening brace of a class-like.
pub struct NoBlankLinesAfterClassOpening;

impl Fixer for NoBlankLinesAfterClassOpening {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\NoBlankLinesAfterClassOpeningFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/NoBlankLinesAfterClassOpeningFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if !s.is_class_like(i) || s.is_member_name(i) {
                continue;
            }
            let end =
                (i + 1..s.len()).find(|&j| s.is_punct(Some(j), b"{") || s.is_punct(Some(j), b";"));
            let Some(ws) = end
                .filter(|&j| s.is_punct(Some(j), b"{") && j + 1 < s.len())
                .map(|j| j + 1)
            else {
                continue;
            };
            let v = &s.at(ws).value;
            if s.kind(ws) != Kind::Whitespace || v.iter().filter(|&&c| c == b'\n').count() <= 1 {
                continue;
            }
            let last = v.iter().rposition(|&c| c == b'\n').unwrap_or(0);
            let want = v[last..].to_vec();
            s.set_value(ws, want);
            changed = true;
        }
        changed
    }
}
