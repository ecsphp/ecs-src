use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{has_open_tag, line_end};
use crate::stream::Stream;

/// Ends each line with "\n" when the first one ends with something else.
#[derive(Clone)]
pub struct LineEndingsSniff {
    pub eol_char: Vec<u8>,
}

impl Default for LineEndingsSniff {
    fn default() -> Self {
        Self {
            eol_char: b"\n".to_vec(),
        }
    }
}

impl Fixer for LineEndingsSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\LineEndingsSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/Files/LineEndingsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = self.clone();
        if let Some(v) = options.get("eolChar").and_then(Value::as_str) {
            rule.eol_char = v.replace("\\r", "\r").replace("\\n", "\n").into_bytes();
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let want: &[u8] = if self.eol_char.is_empty() {
            b"\n"
        } else {
            &self.eol_char
        };
        if !has_open_tag(s, true) {
            return false;
        }
        let found = line_end(s);
        let source = s.render();
        // a file of one line without an end reads as "\n"
        if found == want || (found == b"\n" && !source.contains(&b'\n')) {
            return false;
        }
        let mut out = Vec::with_capacity(source.len());
        let mut rest = source.as_slice();
        while !rest.is_empty() {
            let at = rest.windows(found.len()).position(|end| end == found);
            let (line, after) = match at {
                Some(at) => (&rest[..at], &rest[at + found.len()..]),
                None => (rest, &rest[rest.len()..]),
            };
            let len = line
                .iter()
                .rposition(|c| !matches!(c, b'\r' | b'\n'))
                .map_or(0, |last| last + 1);
            out.extend_from_slice(&line[..len]);
            out.extend_from_slice(want);
            rest = after;
        }
        if out == source {
            return false;
        }
        s.reload(&out);
        true
    }
}
