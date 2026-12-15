use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts an empty class or function body on the declaration line: "function f() {}".
pub struct SingleLineEmptyBody;

impl Fixer for SingleLineEmptyBody {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Basic\SingleLineEmptyBodyFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Basic/SingleLineEmptyBodyFixer.php")
    }

    fn priority(&self) -> i32 {
        -19
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (1..s.len()).rev() {
            if !declares_body(s, i) {
                continue;
            }
            let end =
                (i + 1..s.len()).find(|&j| s.is_punct(Some(j), b"{") || s.is_punct(Some(j), b";"));
            let Some(open) = end.filter(|&j| {
                s.is_punct(Some(j), b"{") && s.is_punct(s.next_non_whitespace(j), b"}")
            }) else {
                continue;
            };
            // only a lone whitespace token goes, as in PHP-CS-Fixer
            if s.kind(open + 1) == Kind::Whitespace && s.is_punct(Some(open + 2), b"}") {
                s.remove_at(open + 1);
                changed = true;
            }
            if s.prev_non_whitespace(open)
                .is_some_and(|p| s.at(p).is_comment())
            {
                continue;
            }
            if s.kind(open - 1) != Kind::Whitespace {
                s.insert_at(open, Token::new(Kind::Whitespace, b" "));
                changed = true;
            } else if s.at(open - 1).value != b" " {
                s.set_value(open - 1, b" ");
                changed = true;
            }
        }
        changed
    }
}

/// The token at i is a function, or a class-like keyword that is not a name.
fn declares_body(s: &Stream, i: usize) -> bool {
    if s.is_keyword(Some(i), b"function") {
        return !s.is_keyword(s.prev_meaningful(i), b"use");
    }
    if !s.is_class_like(i) || s.is_member_name(i) {
        return false;
    }
    if s.is_keyword(Some(i), b"enum")
        && !s
            .next_non_whitespace(i)
            .is_some_and(|n| s.kind(n) == Kind::Ident)
    {
        return false;
    }
    let before = s.prev_meaningful(i);
    let is_argument_name = s.is_punct(s.next_meaningful(i), b":")
        && (s.is_punct(before, b"(") || s.is_punct(before, b","));
    !is_argument_name
}
