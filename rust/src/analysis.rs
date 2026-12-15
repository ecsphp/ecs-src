//! Questions about PHP structure that several rules ask of a token stream.

use crate::stream::Stream;
use crate::token::Kind;

impl Stream {
    /// Whitespace without a line break.
    pub fn is_inline_space(&self, i: usize) -> bool {
        self.tokens()
            .get(i)
            .is_some_and(|t| t.kind == Kind::Whitespace && !t.has_newline())
    }

    /// The "(" at i opens a cast like "(int)". Unlike cast_type_at, this does
    /// not look at what comes before it.
    pub fn is_cast_paren(&self, i: usize) -> bool {
        self.next_non_whitespace(i)
            .filter(|&n| self.at(n).names_cast_type())
            .is_some_and(|n| self.is_punct(self.next_non_whitespace(n), b")"))
    }

    /// The "[" at i is an offset access, not an array literal.
    pub fn is_offset_open(&self, i: usize) -> bool {
        let Some(p) = self.prev_non_whitespace(i) else {
            return false;
        };
        let prev = self.at(p);
        if matches!(prev.kind, Kind::Variable | Kind::Ident | Kind::String) {
            return true;
        }
        if prev.value == b")" {
            // "(object)[...]" casts an array literal
            return self
                .match_backward(p)
                .is_none_or(|open| !self.is_cast_paren(open));
        }
        prev.value == b"]"
    }

    /// The token at i is the keyword class, interface, trait or enum.
    pub fn is_class_like(&self, i: usize) -> bool {
        [&b"class"[..], b"interface", b"trait", b"enum"]
            .iter()
            .any(|word| self.is_keyword(Some(i), word))
    }

    /// The token at i sits directly in a class, interface, trait or enum body.
    pub fn in_class_like_body(&self, i: usize) -> bool {
        let mut depth = 0;
        for j in (0..i).rev() {
            if self.is_punct(Some(j), b"}") {
                depth += 1;
            } else if self.is_punct(Some(j), b"{") {
                if depth == 0 {
                    return self.brace_opens_class_like(j);
                }
                depth -= 1;
            }
        }
        false
    }

    fn brace_opens_class_like(&self, brace: usize) -> bool {
        for j in (0..brace).rev() {
            let t = self.at(j);
            if t.kind == Kind::Punct && matches!(t.value.as_slice(), b";" | b"{" | b"}") {
                return false;
            }
            if self.is_class_like(j) {
                return true;
            }
        }
        false
    }

    /// The token at i follows "->", "?->" or "::", so it is a member name.
    pub fn is_member_name(&self, i: usize) -> bool {
        self.prev_non_whitespace(i)
            .is_some_and(|p| matches!(self.at(p).value.as_slice(), b"->" | b"?->" | b"::"))
    }
}
