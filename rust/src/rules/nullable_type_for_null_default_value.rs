use super::nullable_type_declaration_for_default_null_value::make_nullable;
use super::parameter_type_hint_spacing::parameter_type;
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::stream::Stream;
use crate::token::Kind;

/// Makes the type of a parameter that defaults to null nullable: "int $a = null" -> "?int $a = null".
pub struct NullableTypeForNullDefaultValue;

impl Fixer for NullableTypeForNullDefaultValue {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\NullableTypeForNullDefaultValueSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/NullableTypeForNullDefaultValueSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in code_tokens(s).into_iter().rev() {
            if s.kind(i) == Kind::Variable
                && defaults_to_null(s, i)
                && let Some((start, end)) = parameter_type(s, i)
                && !is_suppressed(s, i)
                && !s.is_punct(Some(end), b")")
            {
                changed |= make_nullable(s, start, end);
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn defaults_to_null(s: &Stream, variable: usize) -> bool {
    let mut value = s
        .next_meaningful(variable)
        .filter(|&equals| s.is_punct(Some(equals), b"="))
        .and_then(|equals| s.next_meaningful(equals));
    if let Some(separator) = value.filter(|_| s.is_punct(value, b"\\")) {
        value = s.next_meaningful(separator);
    }
    value.is_some_and(|i| s.kind(i) == Kind::Ident && s.at(i).value.eq_ignore_ascii_case(b"null"))
}

/// "@phpcsSuppress SlevomatCodingStandard.TypeHints" in the doc comment of the function
fn is_suppressed(s: &Stream, parameter: usize) -> bool {
    const RULE: &[u8] = b"SlevomatCodingStandard.TypeHints.NullableTypeForNullDefaultValue.";
    let doc = (0..parameter)
        .rev()
        .take_while(|&j| !s.is_any_punct(Some(j), &[b";", b"{", b"}"]))
        .find(|&j| s.kind(j) == Kind::DocComment);
    doc.is_some_and(|doc| {
        let words: Vec<&[u8]> = s
            .at(doc)
            .value
            .split(u8::is_ascii_whitespace)
            .filter(|word| !word.is_empty())
            .collect();
        words
            .windows(2)
            .any(|pair| pair[0] == b"@phpcsSuppress" && RULE.starts_with(&[pair[1], b"."].concat()))
    })
}
