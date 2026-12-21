use crate::calls::{is_namespace_operator, relex};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::phpcs::line_end;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Sets one blank line before and after a namespace declaration.
pub struct NamespaceSpacing;

impl Fixer for NamespaceSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\NamespaceSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/NamespaceSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let eol = line_end(s);
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            if !s.is_keyword(Some(i), b"namespace") || is_namespace_operator(s, i) {
                continue;
            }
            let end = s.next_punct(i, &[b";", b"{"]);
            if let Some(end) = end.filter(|_| s.is_punct(end, b";"))
                && let Some(next) = s.next_non_whitespace(end)
            {
                changed |= set_blank_line(s, end, next, eol);
            }
            if let Some(before) = s.prev_non_whitespace(i)
                && set_blank_line(s, before, i, eol)
            {
                if s.kind(before) == Kind::OpenTag {
                    s.set_value(before, b"<?php");
                }
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// Leaves one empty line between the neighbors.
fn set_blank_line(s: &mut Stream, before: usize, after: usize, eol: &[u8]) -> bool {
    let gap: Vec<u8> = s.tokens()[before + 1..after]
        .iter()
        .flat_map(|t| t.value.to_vec())
        .collect();
    let breaks = gap.windows(eol.len()).filter(|w| *w == eol).count();
    if breaks == 2 {
        return false;
    }
    let blank = Token::new(Kind::Whitespace, eol.repeat(2));
    for j in before + 1..after {
        s.clear(j);
    }
    s.insert_at(before + 1, blank);
    true
}
