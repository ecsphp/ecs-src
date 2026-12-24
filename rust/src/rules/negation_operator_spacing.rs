use super::spread_operator_spacing::fix_found;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::option_values::config_int;
use crate::stream::Stream;
use crate::token::Kind;

/// Sets the spaces after the minus of a negative value, none unless set:
/// "- $a" -> "-$a".
#[derive(Clone, Copy, Default)]
pub struct NegationOperatorSpacing {
    pub spaces: usize,
}

impl Fixer for NegationOperatorSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Operators\NegationOperatorSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Operators/NegationOperatorSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let spaces = config_int(options, "spacesCount", self.spaces as i64).max(0) as usize;
        Some(Box::new(NegationOperatorSpacing { spaces }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.spaces > 0 {
            // Slevomat adds one space in each pass
            return fix_found(s, negations, |f, i| {
                let found = match f.is_space(i + 1) {
                    true => f.content(i + 1).len(),
                    false => 0,
                };
                if self.spaces > found {
                    f.add(i, b" ");
                } else if self.spaces < found {
                    f.replace_tabs(i + 1, b"");
                }
            });
        }
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            let is_negation = s.is_punct(Some(i), b"-")
                && s.prev_meaningful(i).is_some_and(|p| !is_operand(s, p));
            // "- -$a" would become "--$a"
            if is_negation
                && i + 2 < s.len()
                && s.kind(i + 1) == Kind::Whitespace
                && !s.at(i + 2).value.starts_with(b"-")
            {
                s.clear(i + 1);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The "-" of each negative value.
fn negations(s: &Stream) -> Vec<usize> {
    let is_negation = |i: &usize| {
        s.is_punct(Some(*i), b"-") && s.prev_meaningful(*i).is_some_and(|p| !is_operand(s, p))
    };
    code_tokens(s).into_iter().filter(is_negation).collect()
}

/// A value ends at i, so that a minus after it subtracts.
fn is_operand(s: &Stream, i: usize) -> bool {
    const NO_OPERANDS: &[&[u8]] = &[
        b"true", b"false", b"null", b"exit", b"die", b"self", b"parent",
    ];
    let t = s.at(i);
    match t.kind {
        Kind::Variable | Kind::Number => true,
        Kind::Ident => {
            s.is_member_name(i) || !NO_OPERANDS.iter().any(|n| t.value.eq_ignore_ascii_case(n))
        }
        Kind::Keyword => s.is_member_name(i),
        Kind::String => t.is_shell_exec() || (t.is_literal() && !t.starts_heredoc()),
        Kind::Punct => match t.value.as_slice() {
            b")" => s
                .match_backward(i)
                .is_none_or(|open| !s.is_cast_paren(open)),
            v => v == b"]" || v == b"}",
        },
        _ => false,
    }
}
