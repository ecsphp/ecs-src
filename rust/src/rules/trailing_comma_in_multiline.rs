use super::no_trailing_comma_in_singleline::category;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds a comma after the last element of a multi-line array, or of the
/// configured elements.
#[derive(Clone, Default)]
pub struct TrailingCommaInMultiline {
    /// Of "arrays", "array_destructuring", "arguments", "parameters" and
    /// "match"; None for the arrays only.
    pub elements: Option<Vec<String>>,
    pub after_heredoc: bool,
}

impl Fixer for TrailingCommaInMultiline {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/TrailingCommaInMultilineFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(v) = options.get("after_heredoc").and_then(Value::as_bool) {
            f.after_heredoc = v;
        }
        if let Some(elements) = options.get("elements").and_then(Value::as_strings) {
            f.elements = Some(elements.into_iter().map(str::to_string).collect());
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for close in (0..s.len()).rev() {
            let closers: &[&[u8]] = match self.elements {
                Some(_) => &[b"]", b")", b"}"],
                None => &[b"]"],
            };
            if !s.is_any_punct(Some(close), closers) {
                continue;
            }
            let Some(open) = s.match_backward(close) else {
                continue;
            };
            if !self.is_included(s, open, close) {
                continue;
            }
            let Some(last) = s.prev_meaningful(close).filter(|&last| last > open) else {
                continue;
            };
            let is_multi_line =
                (last + 1..close).any(|k| s.kind(k) == Kind::Whitespace && s.at(k).has_newline());
            // PHP before 7.3 needs the line break after a heredoc
            if is_multi_line
                && !s.is_any_punct(Some(last), &[b",", b"..."])
                && (self.after_heredoc || !s.at(last).ends_heredoc())
            {
                s.insert_at(last + 1, Token::new(Kind::Punct, b","));
                changed = true;
            }
        }
        changed
    }
}

impl TrailingCommaInMultiline {
    fn is_included(&self, s: &Stream, open: usize, close: usize) -> bool {
        let Some(elements) = &self.elements else {
            return !s.is_offset_open(open) && !is_destructuring(s, open, close);
        };
        let has = |element: &str| elements.iter().any(|e| e == element);
        match category(s, open) {
            "array_destructuring" => {
                has("array_destructuring") || (s.is_punct(Some(close), b")") && has("arguments"))
            }
            "group_import" | "" => false,
            element => has(element),
        }
    }
}

/// "[...] =", "as [...]" and "as $key => [...]"
fn is_destructuring(s: &Stream, open: usize, close: usize) -> bool {
    let mut prev = s.prev_meaningful(open);
    if let Some(arrow) = prev.filter(|_| s.is_punct(prev, b"=>")) {
        prev = s
            .prev_meaningful(arrow)
            .filter(|&key| s.kind(key) == Kind::Variable)
            .and_then(|key| s.prev_meaningful(key));
        return s.is_keyword(prev, b"as");
    }
    s.is_keyword(prev, b"as") || s.is_punct(s.next_meaningful(close), b"=")
}
