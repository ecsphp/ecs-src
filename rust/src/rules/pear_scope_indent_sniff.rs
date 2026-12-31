use super::scope_indent_sniff::{ScopeIndent, indent};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

/// Indents each line by 4 spaces per scope, with a "case" below its "switch".
#[derive(Clone)]
pub struct PearScopeIndentSniff {
    pub options: ScopeIndent,
}

impl Default for PearScopeIndentSniff {
    fn default() -> Self {
        Self {
            options: ScopeIndent::new(false),
        }
    }
}

impl Fixer for PearScopeIndentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\WhiteSpace\ScopeIndentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PEAR/Sniffs/WhiteSpace/ScopeIndentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            options: self.options.clone().with_config(options)?,
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        indent(s, &self.options)
    }
}
