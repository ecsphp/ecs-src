use super::return_type_declaration_sniff::return_type_colon;
use super::spread_operator_spacing::fix_found;
use crate::array_items::set_space_after;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::option_values::config_int_or_text;
use crate::phpcs_fixer::PhpcsFixer;
use crate::stream::Stream;
use crate::token::Kind;

/// Formats a return type as "): ?type", with before_colon spaces before the colon.
#[derive(Clone, Copy, Default)]
pub struct ReturnTypeHintSpacing {
    pub before_colon: usize,
}

impl Fixer for ReturnTypeHintSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/ReturnTypeHintSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let spaces =
            config_int_or_text(options, "spacesCountBeforeColon", self.before_colon as i64);
        Some(Box::new(ReturnTypeHintSpacing {
            before_colon: spaces.max(0) as usize,
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.before_colon > 0 {
            let colons = |s: &Stream| -> Vec<usize> {
                let tokens = code_tokens(s).into_iter();
                tokens.filter_map(|i| return_type_colon(s, i)).collect()
            };
            return fix_found(s, colons, |f, colon| self.fix_colon(f, colon));
        }
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            let Some(colon) = return_type_colon(s, i) else {
                continue;
            };
            let Some((close, start)) = s.prev_meaningful(colon).zip(s.next_meaningful(colon))
            else {
                continue;
            };
            if s.is_punct(Some(start), b"?") && s.kind(start + 1) == Kind::Whitespace {
                s.clear(start + 1);
                changed = true;
            }
            changed |= set_space_after(s, colon, b" ") || close + 1 < colon;
            for j in close + 1..colon {
                s.clear(j);
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

impl ReturnTypeHintSpacing {
    /// The sniff as Slevomat runs it on the colon of a return type.
    fn fix_colon(&self, f: &PhpcsFixer, colon: usize) {
        let Some(start) = f.next_effective(colon + 1) else {
            return;
        };
        if !f.is_space(colon + 1) {
            f.changeset(|| f.add(colon, b" "));
        } else if f.content(colon + 1) != b" " {
            f.changeset(|| f.replace_tabs(colon + 1, b" "));
        }
        if f.is(start, b"?") && f.is_space(start + 1) {
            f.changeset(|| f.replace_tabs(start + 1, b""));
        }
        let expected = vec![b' '; self.before_colon];
        if f.is(colon - 1, b")") {
            f.changeset(|| f.add(colon - 1, &expected));
        } else if f.content(colon - 1) != expected {
            f.changeset(|| f.replace_tabs(colon - 1, &expected));
        }
    }
}
