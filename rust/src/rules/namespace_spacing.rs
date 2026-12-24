use crate::calls::{is_namespace_operator, relex};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::option_values::config_int;
use crate::phpcs::line_end;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Sets the blank lines before and after a namespace declaration, one each
/// unless set.
#[derive(Clone, Copy)]
pub struct NamespaceSpacing {
    pub before: i64,
    pub after: i64,
}

impl Default for NamespaceSpacing {
    fn default() -> Self {
        NamespaceSpacing {
            before: 1,
            after: 1,
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(NamespaceSpacing {
            before: config_int(options, "linesCountBeforeNamespace", self.before),
            after: config_int(options, "linesCountAfterNamespace", self.after),
        }))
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
                changed |= set_blank_lines(s, end, next, eol, self.after);
            }
            if let Some(before) = s.prev_non_whitespace(i)
                && set_blank_lines(s, before, i, eol, self.before)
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

/// Leaves so many empty lines between the neighbors.
fn set_blank_lines(s: &mut Stream, before: usize, after: usize, eol: &[u8], lines: i64) -> bool {
    let gap: Vec<u8> = s.tokens()[before + 1..after]
        .iter()
        .flat_map(|t| t.value.to_vec())
        .collect();
    let breaks = gap.windows(eol.len()).filter(|w| *w == eol).count();
    if breaks as i64 - 1 == lines {
        return false;
    }
    let blank = Token::new(Kind::Whitespace, eol.repeat((lines + 1).max(0) as usize));
    for j in before + 1..after {
        s.clear(j);
    }
    s.insert_at(before + 1, blank);
    true
}
