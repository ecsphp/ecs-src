use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes the space around the concatenation ".", or with spacing "one" puts a
/// single space on each side.
#[derive(Clone, Copy)]
pub struct ConcatSpace {
    pub none: bool,
}

impl Default for ConcatSpace {
    fn default() -> Self {
        ConcatSpace { none: true }
    }
}

impl Fixer for ConcatSpace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\ConcatSpaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/ConcatSpaceFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(spacing) = options.get("spacing").and_then(Value::as_str) {
            f.none = spacing == "none";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !self.none {
            return space_around(s, |s, i| s.is_punct(Some(i), b"."));
        }
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_punct(Some(i), b".") {
                continue;
            }
            // "1 . 2" without the space is a float
            let is_integer =
                |i: usize| s.kind(i) == Kind::Number && s.at(i).value.iter().all(|&c| c != b'.');
            let after = s.is_inline_space(i + 1)
                && !s
                    .next_non_whitespace(i)
                    .is_some_and(|n| is_integer(n) || s.at(n).is_comment());
            let before = i > 0
                && s.is_inline_space(i - 1)
                && !s
                    .prev_non_whitespace(i)
                    .is_some_and(|p| is_integer(p) || s.at(p).is_line_comment());
            if after {
                s.remove_at(i + 1);
            }
            if before {
                s.remove_at(i - 1);
            }
            changed |= after || before;
        }
        changed
    }
}

/// Puts a single space on each side of the operators that is_operator finds,
/// keeping line breaks and the space next to a comment.
pub fn space_around(s: &mut Stream, is_operator: impl Fn(&Stream, usize) -> bool) -> bool {
    let is_comment =
        |s: &Stream, i: Option<usize>| i.is_some_and(|i| i < s.len() && s.at(i).is_comment());
    let mut changed = false;
    let mut i = 0;
    while i < s.len() {
        if !is_operator(s, i) {
            i += 1;
            continue;
        }
        if i > 0 {
            if s.kind(i - 1) == Kind::Whitespace {
                let prev = s.at(i - 1);
                if !prev.has_newline() && prev.value != b" " && !is_comment(s, i.checked_sub(2)) {
                    s.set_value(i - 1, b" ");
                    changed = true;
                }
            } else {
                s.insert_at(i, Token::new(Kind::Whitespace, b" "));
                i += 1;
                changed = true;
            }
        }
        if i + 1 < s.len() {
            if s.kind(i + 1) == Kind::Whitespace {
                let next = s.at(i + 1);
                if !next.has_newline() && next.value != b" " && !is_comment(s, Some(i + 2)) {
                    s.set_value(i + 1, b" ");
                    changed = true;
                }
            } else {
                s.insert_at(i + 1, Token::new(Kind::Whitespace, b" "));
                changed = true;
            }
        }
        i += 1;
    }
    changed
}
