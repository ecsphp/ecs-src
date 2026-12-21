use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::Names;
use crate::stream::Stream;
use crate::token::Kind;

use super::slevomat_type_hint_format::{
    Format, FormatHint, bool_option, each_type_hint, fix_type_hint, is_function_token, is_variable,
    nullability, string_option,
};

/// Formats the spaces, the short nullable and the null position of native
/// union type hints.
#[derive(Clone, Default)]
pub struct UnionTypeHintFormat {
    disable: bool,
    with_spaces: String,
    format: Format,
}

impl Fixer for UnionTypeHintFormat {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\UnionTypeHintFormatSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/UnionTypeHintFormatSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(UnionTypeHintFormat {
            disable: !bool_option(options, "enable", true),
            with_spaces: string_option(options, "withSpaces"),
            format: Format::from_config(options),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        // without options the sniff changes nothing
        let nothing_set = self.with_spaces.is_empty()
            && self.format.short_nullable.is_empty()
            && self.format.null_position.is_empty();
        if self.disable || nothing_set {
            return false;
        }
        fix_file(s, |f| {
            let n = Names::new(f);
            for i in 0..f.len() {
                if is_variable(f, i) || is_function_token(f, i) {
                    each_type_hint(f, &n, i, |t| self.check(f, &n, t));
                }
            }
        })
    }
}

impl UnionTypeHintFormat {
    fn check(&self, f: &PhpcsFixer, n: &Names, t: &FormatHint) {
        let count = t.hint.matches('|').count() + 1;
        if count > 1 {
            match self.with_spaces.as_str() {
                "no" => {
                    if (t.start + 1..t.end).any(|i| f.kind(i) == Kind::Whitespace) {
                        fix_type_hint(f, t, t.hint.as_bytes());
                    }
                }
                "yes" => {
                    let unspaced = (t.start..t.end).any(|i| {
                        n.is_type_operator(i)
                            && f.is(i, b"|")
                            && (f.content(i - 1) != b" " || f.content(i + 1) != b" ")
                    });
                    if unspaced {
                        let spaced = t.hint.split('|').collect::<Vec<_>>().join(" | ");
                        fix_type_hint(f, t, spaced.as_bytes());
                    }
                }
                _ => {}
            }
        }
        nullability(f, n, t, &self.format, count);
    }
}
