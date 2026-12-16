use super::no_spaces_after_function_name::closes_instantiation;
use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part, Token};

/// Puts each call of a method chain on its own line; method_chaining_indentation
/// indents them.
pub struct MethodChainingNewline;

impl Fixer for MethodChainingNewline {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Spacing\MethodChainingNewlineFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Spacing/MethodChainingNewlineFixer.php")
    }

    fn priority(&self) -> i32 {
        39
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !s.tokens().iter().any(|t| t.is(Kind::Punct, b"->")) {
            return false;
        }
        let mut breaks = Vec::new();
        let mut chain = Chain {
            s,
            parts: php_tokens(s),
        };
        let mut k = 1;
        // Symplify counts the tokens once, so each new one hides one at the end
        let count = chain.parts.len();
        while k < count {
            if chain.is_punct(k, b"->") && chain.should_break(k) {
                breaks.push(chain.parts[k].at);
                chain.parts.insert(
                    k,
                    PhpToken {
                        value: b"\n",
                        kind: Kind::Whitespace,
                        at: 0,
                    },
                );
                k += 1;
            }
            k += 1;
        }
        for &i in breaks.iter().rev() {
            if s.kind(i - 1) == Kind::Whitespace {
                let space = [s.at(i - 1).value.as_slice(), b"\n"].concat();
                s.set_value(i - 1, space);
            } else {
                s.insert_at(i, Token::new(Kind::Whitespace, b"\n"));
            }
        }
        !breaks.is_empty()
    }
}

/// A token like PHP has it. Symplify compares the text of tokens, so a cast must
/// be one, and the braces of "{$a}" in a string must be tokens of their own.
struct PhpToken<'a> {
    value: &'a [u8],
    kind: Kind,
    /// index in the stream
    at: usize,
}

fn php_tokens(s: &Stream) -> Vec<PhpToken<'_>> {
    let mut parts = Vec::with_capacity(s.len());
    // for each open string, whether its last part ends with "{$"
    let mut braces: Vec<bool> = Vec::new();
    let mut at = 0;
    while at < s.len() {
        let t = s.at(at);
        let mut add = |value, kind| parts.push(PhpToken { value, kind, at });
        if let Some(close) = cast_end(s, at) {
            add(b"(cast)", Kind::Unknown);
            at = close + 1;
            continue;
        }
        if t.kind != Kind::String || t.part == Part::Whole {
            add(&t.value, t.kind);
            at += 1;
            continue;
        }
        let mut value = t.value.as_slice();
        if t.part != Part::Head
            && braces.pop() == Some(true)
            && let Some(rest) = value.strip_prefix(b"}")
        {
            add(b"}", Kind::Punct);
            value = rest;
        }
        let opens = t.part != Part::Tail
            && value.ends_with(b"{")
            && at + 1 < s.len()
            && s.at(at + 1).value.starts_with(b"$");
        if opens {
            value = &value[..value.len() - 1];
        }
        if !value.is_empty() {
            add(value, Kind::String);
        }
        if opens {
            add(b"{", Kind::Punct);
        }
        if t.part != Part::Tail {
            braces.push(opens);
        }
        at += 1;
    }
    parts
}

/// The ")" of the cast that the "(" at i opens, with only blanks in it.
fn cast_end(s: &Stream, i: usize) -> Option<usize> {
    if !s.is_punct(Some(i), b"(") {
        return None;
    }
    let skip_blanks = |j: usize| {
        let is_blank = |t: &Token| {
            t.kind == Kind::Whitespace && t.value.iter().all(|c| matches!(c, b' ' | b'\t'))
        };
        j + usize::from(s.tokens().get(j).is_some_and(is_blank))
    };
    let name = skip_blanks(i + 1);
    let t = s.tokens().get(name)?;
    let is_type = t.names_cast_type()
        || (matches!(t.kind, Kind::Ident | Kind::Keyword) && t.value.eq_ignore_ascii_case(b"void"));
    let close = skip_blanks(name + 1);
    (is_type && close < s.len() && s.is_punct(Some(close), b")")).then_some(close)
}

struct Chain<'a> {
    s: &'a Stream,
    parts: Vec<PhpToken<'a>>,
}

impl Chain<'_> {
    fn is_punct(&self, i: usize, v: &[u8]) -> bool {
        self.parts[i].kind == Kind::Punct && self.parts[i].value == v
    }

    fn is_any_keyword(&self, i: usize, words: &[&[u8]]) -> bool {
        self.parts[i].kind == Kind::Keyword
            && words
                .iter()
                .any(|word| self.parts[i].value.eq_ignore_ascii_case(word))
    }

    fn is_line_break(&self, i: usize) -> bool {
        self.parts[i].kind == Kind::Whitespace && self.parts[i].value.contains(&b'\n')
    }

    fn spans_lines(&self, from: usize, to: usize) -> bool {
        self.parts[from..=to]
            .iter()
            .any(|t| t.value.contains(&b'\n'))
    }

    fn is_trivia(&self, i: usize) -> bool {
        matches!(
            self.parts[i].kind,
            Kind::Whitespace | Kind::Comment | Kind::DocComment
        )
    }

    fn prev_meaningful(&self, i: usize) -> Option<usize> {
        (0..i).rev().find(|&j| !self.is_trivia(j))
    }

    fn next_meaningful(&self, i: usize) -> Option<usize> {
        (i + 1..self.parts.len()).find(|&j| !self.is_trivia(j))
    }

    fn should_break(&self, arrow: usize) -> bool {
        for i in (0..arrow).rev() {
            let t = &self.parts[i];
            if self.is_punct(i, b")") && !closes_instantiation(self.s, t.at) {
                return self.should_break_after(i, arrow);
            }
            if t.kind == Kind::Variable || self.is_any_keyword(i, &[b"new"]) || t.value == b"(" {
                return false;
            }
        }
        false
    }

    fn should_break_after(&self, close: usize, arrow: usize) -> bool {
        !self.spans_lines(close, arrow)
            && !self.is_short_without_arguments(arrow)
            && !self.is_compared(arrow)
            && !self.is_in_condition(arrow)
            && !self.is_in_call_or_array(close)
            && !self.follows_function_call(close)
            && !self
                .block_start(close)
                .is_some_and(|open| self.spans_lines(open, close))
    }

    fn is_compared(&self, arrow: usize) -> bool {
        self.has_comparison((0..arrow).rev(), &[b")", b"]"], &[b"(", b"["])
            || self.has_comparison(arrow + 1..self.parts.len(), &[b"(", b"["], &[b")", b"]"])
    }

    fn has_comparison(
        &self,
        indexes: impl Iterator<Item = usize>,
        opens: &[&[u8]],
        closes: &[&[u8]],
    ) -> bool {
        let mut nesting = 0;
        for i in indexes {
            let v = self.parts[i].value;
            if opens.contains(&v) {
                nesting += 1;
            } else if closes.contains(&v) {
                if nesting == 0 {
                    return false;
                }
                nesting -= 1;
            } else if nesting == 0 {
                if matches!(v, b";" | b"{" | b"}") {
                    return false;
                }
                if self.is_comparison(i) {
                    return true;
                }
            }
        }
        false
    }

    fn is_comparison(&self, i: usize) -> bool {
        let t = &self.parts[i];
        self.is_any_keyword(i, &[b"and", b"or", b"xor"])
            || t.kind == Kind::Punct
                && matches!(
                    t.value,
                    b"<" | b">"
                        | b"&&"
                        | b"||"
                        | b"=="
                        | b"!="
                        | b"<>"
                        | b"==="
                        | b"!=="
                        | b"<="
                        | b">="
                        | b"<=>"
                )
    }

    /// The chain is directly in the parentheses of if, elseif, while or switch.
    fn is_in_condition(&self, arrow: usize) -> bool {
        let mut nesting = 0;
        for i in (0..arrow).rev() {
            match self.parts[i].value {
                b")" | b"]" => nesting += 1,
                b"(" | b"[" if nesting > 0 => nesting -= 1,
                b"(" => {
                    const CONTROL: &[&[u8]] = &[b"if", b"elseif", b"while", b"switch"];
                    return self
                        .prev_meaningful(i)
                        .is_some_and(|p| self.is_any_keyword(p, CONTROL));
                }
                b"[" => return false,
                b";" | b"{" | b"}" if nesting == 0 => return false,
                _ => {}
            }
        }
        false
    }

    /// A name of up to 5 characters, then "()".
    fn is_short_without_arguments(&self, arrow: usize) -> bool {
        let is = |i: Option<usize>, v: &[u8]| i.is_some_and(|i| self.parts[i].value == v);
        let Some(name) = self.next_meaningful(arrow) else {
            return false;
        };
        let t = &self.parts[name];
        let open = self.next_meaningful(name);
        t.kind == Kind::Ident
            && t.value.len() <= 5
            && is(open, b"(")
            && is(open.and_then(|open| self.next_meaningful(open)), b")")
    }

    /// Counts the ")" it starts on, so the "(" of it does not end the search.
    fn is_in_call_or_array(&self, close: usize) -> bool {
        let mut nesting = 0;
        for i in (0..=close).rev() {
            if self.is_line_break(i) {
                return false;
            }
            match self.parts[i].value {
                b"[" | b"." => return true,
                b"::" => return true,
                b")" => nesting -= 1,
                b"(" if nesting == 0 => return true,
                b"(" => nesting += 1,
                _ if self.is_any_keyword(i, &[b"array"]) => {
                    let next = self.next_meaningful(i);
                    if next.is_some_and(|next| self.parts[next].value == b"(") {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn follows_function_call(&self, close: usize) -> bool {
        for i in (0..=close).rev() {
            if self.parts[i].value == b"clone" {
                return true;
            }
            if self.parts[i].value == b"(" {
                return self.starts_statement(i);
            }
            if self.is_line_break(i) {
                return false;
            }
        }
        false
    }

    /// The function called at open follows "{", "return" or "::".
    fn starts_statement(&self, open: usize) -> bool {
        let prev = |i: usize| {
            (0..i)
                .rev()
                .find(|&j| self.parts[j].kind != Kind::Whitespace)
        };
        let Some(name) = prev(open).filter(|&name| self.is_name(name)) else {
            return false;
        };
        prev(name).is_some_and(|p| {
            matches!(self.parts[p].value, b"{" | b"::") || self.is_any_keyword(p, &[b"return"])
        })
    }

    /// exit, die and eval are no names for PHP.
    fn is_name(&self, i: usize) -> bool {
        let t = &self.parts[i];
        let is_construct = matches!(
            t.value.to_ascii_lowercase().as_slice(),
            b"exit" | b"die" | b"eval"
        );
        t.kind == Kind::Ident
            && (!is_construct
                || self
                    .prev_meaningful(i)
                    .is_some_and(|p| matches!(self.parts[p].value, b"->" | b"?->" | b"::")))
    }

    fn block_start(&self, close: usize) -> Option<usize> {
        let mut depth = 0;
        (0..=close).rev().find(|&i| {
            if self.is_punct(i, b")") {
                depth += 1;
            } else if self.is_punct(i, b"(") {
                depth -= 1;
            }
            depth == 0
        })
    }
}
