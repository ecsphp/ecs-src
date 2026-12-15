use crate::calls::{is_global_call, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Silences deprecations: "@trigger_error('text', E_USER_DEPRECATED)".
pub struct ErrorSuppression;

impl Fixer for ErrorSuppression {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\ErrorSuppressionFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/ErrorSuppressionFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.at(i).value.eq_ignore_ascii_case(b"trigger_error")
                || !is_global_call(s, i)
                || !is_deprecation(s, i)
            {
                continue;
            }
            let slash = s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"\\"));
            let start = slash.unwrap_or(i);
            if !s.is_punct(s.prev_meaningful(start), b"@") {
                s.insert_at(start, punct(b"@"));
                changed = true;
            }
        }
        changed
    }
}

/// The last argument of the call is E_USER_DEPRECATED.
fn is_deprecation(s: &Stream, name: usize) -> bool {
    let close = s
        .next_meaningful(name)
        .and_then(|open| s.match_forward(open));
    let mut last = close.and_then(|close| s.prev_meaningful(close));
    if s.is_punct(last, b",") {
        last = last.and_then(|comma| s.prev_meaningful(comma));
    }
    last.is_some_and(|last| s.at(last).value == b"E_USER_DEPRECATED")
}
