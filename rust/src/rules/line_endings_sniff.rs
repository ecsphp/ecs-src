use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::{has_open_tag, line_end};
use crate::stream::Stream;

/// Ends each line with "\n" when the first one ends with something else.
pub struct LineEndingsSniff;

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

    fn fix(&self, s: &mut Stream) -> bool {
        let found = line_end(s);
        if found == b"\n" || !has_open_tag(s, true) {
            return false;
        }
        let source = s.render();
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
            out.push(b'\n');
            rest = after;
        }
        *s = Stream::from_source(&out);
        true
    }
}
