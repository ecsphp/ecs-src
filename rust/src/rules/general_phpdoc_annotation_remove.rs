use crate::docblock::remove_doc_lines;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

/// Removes the doc comment lines of the annotations it is configured with:
/// "annotations": ["author"] drops "@author Foo". Without options it removes
/// nothing.
#[derive(Clone)]
pub struct GeneralPhpdocAnnotationRemove {
    annotations: Vec<String>,
    case_sensitive: bool,
}

impl Default for GeneralPhpdocAnnotationRemove {
    fn default() -> Self {
        Self {
            annotations: Vec::new(),
            case_sensitive: true,
        }
    }
}

impl Fixer for GeneralPhpdocAnnotationRemove {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocAnnotationRemoveFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/GeneralPhpdocAnnotationRemoveFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    /// It does nothing without options, so it only runs with a config.
    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        if let Some(items) = options.get("annotations").and_then(Value::as_array) {
            configured.annotations = items
                .iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect();
        }
        if let Some(case_sensitive) = options.get("case_sensitive").and_then(Value::as_bool) {
            configured.case_sensitive = case_sensitive;
        }
        Some(Box::new(configured))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.annotations.is_empty() {
            return false;
        }
        remove_doc_lines(s, |line| self.is_removed(&line.content))
    }
}

impl GeneralPhpdocAnnotationRemove {
    fn is_removed(&self, content: &[u8]) -> bool {
        let start = content.iter().take_while(|&&c| c == b' ').count();
        let Some(rest) = content[start..].strip_prefix(b"@") else {
            return false;
        };
        let len = rest
            .iter()
            .take_while(|&&c| c == b'_' || c == b'-' || c.is_ascii_alphanumeric())
            .count();
        if len == 0 {
            return false;
        }
        let name = String::from_utf8_lossy(&rest[..len]);
        self.annotations.iter().any(|tag| {
            if self.case_sensitive {
                *tag == name
            } else {
                tag.to_lowercase() == name.to_lowercase()
            }
        })
    }
}
