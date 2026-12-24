use std::path::Path;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds "public" to a class constant without a visibility when "fixable" is
/// on; fixes nothing with the default options.
#[derive(Clone, Copy, Default)]
pub struct ClassConstantVisibility {
    pub fixable: bool,
}

impl Fixer for ClassConstantVisibility {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\ClassConstantVisibilitySniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/ClassConstantVisibilitySniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_report_only(&self) -> bool {
        !self.fixable
    }

    fn reports_on(&self, _: &Path) -> bool {
        false
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(fixable) = options.get("fixable").and_then(Value::as_bool) {
            f.fixable = fixable;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !self.fixable {
            return false;
        }
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_keyword(Some(i), b"const") || !s.in_class_like_body(i) {
                continue;
            }
            let mut visibility = s.prev_meaningful(i);
            if s.is_keyword(visibility, b"final") {
                visibility = visibility.and_then(|v| s.prev_meaningful(v));
            }
            if s.is_any_keyword(visibility, &[b"public", b"protected", b"private"]) {
                continue;
            }
            s.insert_slice_at(
                i,
                vec![
                    Token::new(Kind::Keyword, b"public"),
                    Token::new(Kind::Whitespace, b" "),
                ],
            );
            changed = true;
        }
        changed
    }
}
