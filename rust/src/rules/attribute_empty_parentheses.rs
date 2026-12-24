use crate::calls::punct;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the empty parentheses of an attribute: "#[Foo()]" -> "#[Foo]", or
/// adds them with use_parentheses.
#[derive(Clone, Copy, Default)]
pub struct AttributeEmptyParentheses {
    pub use_parentheses: bool,
}

impl Fixer for AttributeEmptyParentheses {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\AttributeNotation\AttributeEmptyParenthesesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}AttributeNotation/AttributeEmptyParenthesesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("use_parentheses").and_then(Value::as_bool) {
            f.use_parentheses = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if s.kind(i) != Kind::AttributeStart {
                continue;
            }
            let mut name = Some(i);
            while let Some(n) = name {
                name = next_attribute(s, n, self.use_parentheses, &mut changed);
            }
        }
        changed
    }
}

/// Fixes the attribute named at i and returns the name of the next one in the
/// same "#[A, B]".
fn next_attribute(
    s: &mut Stream,
    i: usize,
    use_parentheses: bool,
    changed: &mut bool,
) -> Option<usize> {
    let mut end = find_end(s, i, true)?;
    if use_parentheses {
        if !s.is_punct(Some(end), b"(") {
            let at = s.prev_meaningful(end).map_or(0, |p| p + 1);
            s.insert_at(at, punct(b")"));
            s.insert_at(at, punct(b"("));
            *changed = true;
            end = find_end(s, i, true)?;
        }
        if s.is_punct(Some(end), b"(") {
            end = find_end(s, s.match_forward(end)?, false)?;
        }
    } else if s.is_punct(Some(end), b"(") {
        if let Some(close) = s
            .next_meaningful(end)
            .filter(|&n| s.is_punct(Some(n), b")"))
        {
            s.remove_and_merge_space(close);
            s.remove_and_merge_space(end);
            *changed = true;
            end = find_end(s, i, true)?;
        }
        if s.is_punct(Some(end), b"(") {
            end = find_end(s, s.match_forward(end)?, false)?;
        }
    }
    if s.kind(end) == Kind::AttributeEnd {
        return None;
    }
    s.next_meaningful(end)
        .filter(|&n| s.kind(n) != Kind::AttributeEnd)
}

/// The next comma, end of the attribute, or "(" when paren is set.
fn find_end(s: &Stream, from: usize, paren: bool) -> Option<usize> {
    (from + 1..s.len()).find(|&j| {
        s.kind(j) == Kind::AttributeEnd
            || s.is_punct(Some(j), b",")
            || (paren && s.is_punct(Some(j), b"("))
    })
}
