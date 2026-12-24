use super::slevomat_require_trailing_comma_in_call::{add_commas, spans_lines};
use crate::array_items::opens_array;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::interpolation::code_tokens;
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Adds a comma after the last item of an array whose closing bracket has its
/// own line; not after a heredoc when enableAfterHeredoc is off.
#[derive(Clone, Copy)]
pub struct TrailingArrayComma {
    pub enable_after_heredoc: bool,
}

impl Default for TrailingArrayComma {
    fn default() -> Self {
        TrailingArrayComma {
            enable_after_heredoc: true,
        }
    }
}

impl Fixer for TrailingArrayComma {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Arrays\TrailingArrayCommaSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Arrays/TrailingArrayCommaSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(enable) = options.get("enableAfterHeredoc").and_then(Value::as_bool) {
            f.enable_after_heredoc = enable;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut ends = Vec::new();
        for i in code_tokens(s) {
            let open = if s.is_keyword(Some(i), b"array") {
                s.next_meaningful(i).filter(|&n| s.is_punct(Some(n), b"("))
            } else {
                Some(i).filter(|&i| opens_short_array(s, i))
            };
            let Some((open, close)) = open.and_then(|open| Some((open, s.match_forward(open)?)))
            else {
                continue;
            };
            if let Some(last) = s.prev_meaningful(close)
                && last > open
                && !s.is_punct(Some(last), b",")
                && spans_lines(s, last + 1, close)
                && (self.enable_after_heredoc || !s.at(last).ends_heredoc())
            {
                ends.push(last);
            }
        }
        add_commas(s, ends)
    }
}

/// Also the "[" that starts a statement: "if ($a) {} [$b] = $c;".
pub(super) fn opens_short_array(s: &Stream, i: usize) -> bool {
    if !s.is_punct(Some(i), b"[") {
        return false;
    }
    let follows_block = s.prev_meaningful(i).is_some_and(|p| {
        let open = s.match_backward(p);
        if s.is_punct(Some(p), b"}") {
            let before = open.and_then(|open| s.prev_meaningful(open));
            !s.is_any_punct(before, &[b"->", b"?->", b"::"])
                && before.is_none_or(|b| s.kind(b) != Kind::Variable)
        } else {
            s.is_punct(Some(p), b")")
                && s.is_any_keyword(
                    open.and_then(|open| s.prev_meaningful(open)),
                    &[b"if", b"elseif", b"while", b"for", b"foreach"],
                )
        }
    });
    follows_block || opens_array(s, i)
}
