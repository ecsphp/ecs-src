use super::array_syntax::to_brackets;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Converts "list($a, $b) = $c" to "[$a, $b] = $c", or with the syntax "long"
/// the other way.
#[derive(Clone, Copy, Default)]
pub struct ListSyntax {
    pub long: bool,
}

impl Fixer for ListSyntax {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ListNotation\ListSyntaxFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ListNotation/ListSyntaxFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(syntax) = options.get("syntax").and_then(Value::as_str) {
            f.long = syntax == "long";
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        self.long || s.index().has_word(b"list")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !self.long {
            return to_brackets(s, b"list");
        }
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_punct(Some(i), b"[") || s.is_offset_open(i) || !is_destructuring(s, i) {
                continue;
            }
            let Some(close) = s.match_forward(i) else {
                continue;
            };
            s.set_value(close, b")");
            s.set_value(i, b"(");
            s.insert_at(i, Token::new(Kind::Keyword, b"list"));
            changed = true;
        }
        changed
    }
}

/// The "[" at open is the target of a destructuring, or in one.
fn is_destructuring(s: &Stream, open: usize) -> bool {
    let after = s.match_forward(open).and_then(|c| s.next_meaningful(c));
    if s.is_punct(after, b"=") {
        return true;
    }
    let (enclosing, seen_as) = enclosing(s, open);
    if let Some(prev) = s.prev_meaningful(open) {
        let in_foreach = || {
            seen_as
                && s.is_punct(enclosing, b"(")
                && enclosing
                    .and_then(|e| s.prev_meaningful(e))
                    .is_some_and(|p| s.at(p).value.eq_ignore_ascii_case(b"foreach"))
        };
        if is_as(s, prev) || (s.is_punct(Some(prev), b"=>") && in_foreach()) {
            return true;
        }
    }
    let Some(enclosing) = enclosing else {
        return false;
    };
    if s.is_punct(Some(enclosing), b"[") {
        return !s.is_offset_open(enclosing) && is_destructuring(s, enclosing);
    }
    s.is_punct(Some(enclosing), b"(")
        && s.prev_meaningful(enclosing)
            .is_some_and(|p| s.at(p).value.eq_ignore_ascii_case(b"list"))
}

fn is_as(s: &Stream, i: usize) -> bool {
    matches!(s.kind(i), Kind::Keyword | Kind::Ident) && s.at(i).value.eq_ignore_ascii_case(b"as")
}

/// The innermost bracket open before i, and whether an "as" is between them.
fn enclosing(s: &Stream, i: usize) -> (Option<usize>, bool) {
    let mut depth = 0;
    let mut seen_as = false;
    for j in (0..i).rev() {
        if s.is_any_punct(Some(j), &[b")", b"]", b"}"]) {
            depth += 1;
        } else if s.is_any_punct(Some(j), &[b"(", b"[", b"{"]) {
            if depth == 0 {
                return (Some(j), seen_as);
            }
            depth -= 1;
        } else if depth == 0 && is_as(s, j) {
            seen_as = true;
        }
    }
    (None, seen_as)
}
