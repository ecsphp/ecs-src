use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Keeps the line breaks before a namespace declaration between the two
/// limits: exactly one blank line by default.
#[derive(Clone, Copy)]
pub struct BlankLinesBeforeNamespace {
    pub min_line_breaks: i64,
    pub max_line_breaks: i64,
}

impl Default for BlankLinesBeforeNamespace {
    fn default() -> Self {
        BlankLinesBeforeNamespace {
            min_line_breaks: 2,
            max_line_breaks: 2,
        }
    }
}

/// The number at key, cut to a whole one.
fn int_option(options: &Value, key: &str) -> Option<i64> {
    match options.get(key)? {
        Value::Number(n) => n.parse::<f64>().ok().map(|n| n as i64),
        _ => None,
    }
}

impl Fixer for BlankLinesBeforeNamespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\NamespaceNotation\BlankLinesBeforeNamespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}NamespaceNotation/BlankLinesBeforeNamespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        -31
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(n) = int_option(options, "min_line_breaks") {
            f.min_line_breaks = n;
        }
        if let Some(n) = int_option(options, "max_line_breaks") {
            f.max_line_breaks = n;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        // 0 stands for the default, as in blink
        let limit = |n: i64| if n == 0 { 2 } else { n };
        let (min, max) = (limit(self.min_line_breaks), limit(self.max_line_breaks));
        let mut changed = false;
        for i in 1..s.len() {
            if !s.is_keyword(Some(i), b"namespace") || s.is_member_name(i) {
                continue;
            }
            let prev = s.at(i - 1);
            if prev.kind != Kind::Whitespace || !prev.has_newline() {
                continue;
            }
            let indent = prev
                .value
                .iter()
                .rposition(|&c| c == b'\n')
                .map_or(0, |p| p + 1);
            let mut breaks = prev.value.iter().filter(|&&c| c == b'\n').count() as i64;
            if breaks < min {
                breaks = min;
            } else if breaks > max {
                breaks = max;
            }
            let breaks = vec![b'\n'; breaks.max(0) as usize];
            let want = [&breaks, &prev.value[indent..]].concat();
            if prev.value != want {
                s.set_value(i - 1, want);
                changed = true;
            }
        }
        changed
    }
}
