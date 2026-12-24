use crate::calls::{called_as, is_global_call, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

/// Silences deprecations: "@trigger_error('text', E_USER_DEPRECATED)". With
/// noise_remaining_usages it drops every other "@".
#[derive(Clone)]
pub struct ErrorSuppression {
    pub mute_deprecation_error: bool,
    pub noise_remaining_usages: bool,
    /// Lowercase names of functions that keep their "@"
    pub noise_remaining_usages_exclude: Vec<String>,
}

impl Default for ErrorSuppression {
    fn default() -> Self {
        ErrorSuppression {
            mute_deprecation_error: true,
            noise_remaining_usages: false,
            noise_remaining_usages_exclude: Vec::new(),
        }
    }
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(v) = options
            .get("mute_deprecation_error")
            .and_then(Value::as_bool)
        {
            f.mute_deprecation_error = v;
        }
        if let Some(v) = options
            .get("noise_remaining_usages")
            .and_then(Value::as_bool)
        {
            f.noise_remaining_usages = v;
        }
        let exclude = options.get("noise_remaining_usages_exclude");
        let exclude = exclude.and_then(Value::as_array).unwrap_or_default();
        let exclude = exclude.iter().filter_map(Value::as_str);
        f.noise_remaining_usages_exclude = exclude.map(str::to_ascii_lowercase).collect();
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.noise_remaining_usages {
            return self.fix_all(s);
        }
        if !self.mute_deprecation_error {
            return false;
        }
        let mut changed = false;
        for i in called_as(s, b"trigger_error").into_iter().rev() {
            if !is_global_call(s, i) || !is_deprecation(s, i) {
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

impl ErrorSuppression {
    /// Drops each "@" but the one of a deprecation and of an excluded function.
    fn fix_all(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = s.len();
        while i > 0 {
            i -= 1;
            if s.is_punct(Some(i), b"@") {
                s.remove_at(i);
                changed = true;
                continue;
            }
            if !is_global_call(s, i) {
                continue;
            }
            let slash = s.prev_meaningful(i).filter(|&p| s.is_punct(Some(p), b"\\"));
            let start = slash.unwrap_or(i);
            let prev = s.prev_meaningful(start);
            let is_silenced = s.is_punct(prev, b"@");
            let name = &s.at(i).value;
            if name.eq_ignore_ascii_case(b"trigger_error") && is_deprecation(s, i) {
                if self.mute_deprecation_error && !is_silenced {
                    s.insert_at(start, punct(b"@"));
                    changed = true;
                }
            } else if let Some(at) = prev.filter(|_| is_silenced)
                // the names to keep are lowercase, the name is compared as written
                && !self
                    .noise_remaining_usages_exclude
                    .iter()
                    .any(|excluded| excluded.as_bytes() == name.as_slice())
            {
                s.remove_at(at);
                changed = true;
            }
            let Some(prev) = prev else {
                break;
            };
            i = prev;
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
