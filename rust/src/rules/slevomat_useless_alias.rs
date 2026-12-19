use super::no_unneeded_import_alias::unneeded_alias;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes an alias equal to the imported name: "use A\B as B;" -> "use A\B;".
pub struct UselessAlias;

impl Fixer for UselessAlias {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\UselessAliasSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/UselessAliasSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.is_keyword(Some(i), b"as")
                && let Some(alias) = unneeded_alias(s, i)
                && let Some(end) = s.next_meaningful(alias)
                && s.is_punct(Some(end), b";")
                && !is_list(s, i)
                && !s.has_comment(i, end)
            {
                let start = match s.kind(i - 1) {
                    Kind::Whitespace => i - 1,
                    _ => i,
                };
                s.replace_range(start, end - 1, Vec::new());
                changed = true;
            }
        }
        changed
    }
}

/// "use A, B as B;"
fn is_list(s: &Stream, i: usize) -> bool {
    (0..i)
        .rev()
        .take_while(|&j| !s.is_keyword(Some(j), b"use"))
        .any(|j| s.is_punct(Some(j), b","))
}
