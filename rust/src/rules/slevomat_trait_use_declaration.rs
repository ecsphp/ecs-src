use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::{line_end, spaces_to_tabs};
use crate::stream::Stream;
use crate::token::Kind;

use super::slevomat_trait_use_order::trait_uses;

/// Splits a trait use: "use A, B;" -> "use A; use B;", one per line.
pub struct SlevomatTraitUseDeclaration;

impl Fixer for SlevomatTraitUseDeclaration {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\TraitUseDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/TraitUseDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (start, end) in trait_uses(s).into_iter().flatten().rev() {
            let commas: Vec<usize> = (start..end)
                .filter(|&i| s.is_punct(Some(i), b","))
                .collect();
            let has_comment =
                (start..end).any(|i| matches!(s.kind(i), Kind::Comment | Kind::DocComment));
            if commas.is_empty() || has_comment || !s.is_punct(Some(end), b";") {
                continue;
            }
            let text = [b";", line_end(s), indent(s, start), b"use "].concat();
            let text = spaces_to_tabs(&text);
            for comma in commas.into_iter().rev() {
                if let Some(name) = s.next_meaningful(comma) {
                    (comma + 1..name).for_each(|i| s.clear(i));
                    s.set_value(comma, text.clone());
                }
            }
            changed = true;
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The blanks right before i.
fn indent(s: &Stream, i: usize) -> &[u8] {
    if i == 0 || s.kind(i - 1) != Kind::Whitespace {
        return b"";
    }
    let v = &s.at(i - 1).value;
    &v[v.iter().rposition(|&c| c == b'\n').map_or(0, |at| at + 1)..]
}
