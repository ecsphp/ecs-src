use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes single-line whitespace just inside parentheses: "( $a )" -> "($a)".
/// With space "single" it puts one space there instead: "($a)" -> "( $a )".
#[derive(Clone, Copy, Default)]
pub struct SpacesInsideParentheses {
    pub single: bool,
}

impl Fixer for SpacesInsideParentheses {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\SpacesInsideParenthesesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/SpacesInsideParenthesesFixer.php")
    }

    fn priority(&self) -> i32 {
        3
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(space) = options.get("space").and_then(Value::as_str) {
            f.single = space == "single";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.single {
            return fix_single(s);
        }
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            // PHP-CS-Fixer has other tokens for the "(A&B)" in a type
            if is_type_group(s, i) {
                i = s.match_forward(i).unwrap_or(i) + 1;
                continue;
            }
            // the space before a trailing comment stays
            if s.is_punct(Some(i), b"(")
                && s.is_inline_space(i + 1)
                && !s.tokens().get(i + 2).is_some_and(|t| t.is_comment())
                && !opens_array(s, i)
                && s.phpcs_cast_type_at(i).is_none()
            {
                s.remove_at(i + 1);
                changed = true;
            }
            if s.is_punct(Some(i), b")")
                && i > 0
                && s.kind(i - 1) == Kind::Whitespace
                && !s.at(i - 1).has_newline()
                && !s.match_backward(i).is_some_and(|open| {
                    opens_array(s, open) || s.phpcs_cast_type_at(open).is_some()
                })
                && !s.is_punct(s.prev_meaningful(i), b",")
            {
                s.remove_at(i - 1);
                i -= 1;
                changed = true;
            }
            i += 1;
        }
        changed
    }
}

/// The "(" at open is in a type like "(A&B)|null".
pub fn is_type_group(s: &Stream, open: usize) -> bool {
    s.is_intersection_group(open)
        && s.next_punct(open, &[b"&"])
            .is_some_and(|glue| s.declared_type(glue).is_some())
}

fn opens_array(s: &Stream, open: usize) -> bool {
    s.is_keyword(s.prev_meaningful(open), b"array")
}

fn fix_single(s: &mut Stream) -> bool {
    let mut changed = false;
    for i in (0..s.len()).rev() {
        if s.is_punct(Some(i), b")") {
            let Some(p) = s.prev_non_whitespace(i) else {
                continue;
            };
            if closes_cast(s, i, p) {
                continue;
            }
            if s.is_punct(Some(p), b"(") {
                if p != i - 1 && !s.at(i - 1).has_newline() {
                    s.remove_at(i - 1);
                    changed = true;
                }
                continue;
            }
            changed |= single_space(s, i - 1, i, p);
        } else if s.is_punct(Some(i), b"(") {
            if s.cast_type_at(i).is_some() {
                continue;
            }
            let Some(n) = s.next_non_whitespace(i) else {
                continue;
            };
            if s.is_punct(Some(n), b")") {
                continue;
            }
            changed |= single_space(s, i + 1, i + 1, n);
        }
    }
    changed
}

fn closes_cast(s: &Stream, close: usize, type_idx: usize) -> bool {
    s.at(type_idx).names_cast_type()
        && s.prev_non_whitespace(type_idx).is_some_and(|open| {
            s.cast_type_at(open).is_some() && s.next_non_whitespace(type_idx) == Some(close)
        })
}

/// One space at ws, between a parenthesis and the token at inner; a line break
/// and the space before a comment stay.
fn single_space(s: &mut Stream, ws: usize, insert_at: usize, inner: usize) -> bool {
    if s.kind(ws) == Kind::Whitespace {
        if s.at(ws).value == b" " || s.at(ws).has_newline() || s.at(inner).is_comment() {
            return false;
        }
        s.set_value(ws, " ");
        return true;
    }
    s.insert_at(insert_at, Token::new(Kind::Whitespace, " "));
    true
}
