use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the whitespace around "->", "?->" and "::", line breaks included
/// unless ignore_newlines is set.
#[derive(Clone, Copy, Default)]
pub struct ObjectOperatorSpacingSniff {
    pub ignore_newlines: bool,
}

impl Fixer for ObjectOperatorSpacingSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\ObjectOperatorSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/WhiteSpace/ObjectOperatorSpacingSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("ignoreNewlines").and_then(Value::as_bool) {
            f.ignore_newlines = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_any_punct(Some(i), &[b"->", b"?->", b"::"]) {
                if i > 0 && s.is_phpcs_space(i - 1) {
                    // the line break of a line comment is part of the comment
                    let newline =
                        s.at(i - 1).has_newline() || (i > 1 && s.at(i - 2).is_line_comment());
                    if !newline || !self.ignore_newlines {
                        i -= usize::from(s.drop_phpcs_space(i - 1));
                        changed = true;
                    }
                }
                if i + 2 < s.len()
                    && s.kind(i + 1) == Kind::Whitespace
                    && !(self.ignore_newlines && s.at(i + 1).has_newline())
                {
                    s.remove_at(i + 1);
                    changed = true;
                }
            }
            i += 1;
        }
        changed
    }
}
