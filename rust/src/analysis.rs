//! Questions about PHP structure that several rules ask of a token stream.

use crate::stream::Stream;
use crate::token::{Kind, Token};

/// What a declared type belongs to; Variable is a parameter or a property.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeOwner {
    Catch,
    Constant,
    Return,
    Variable,
}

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
        let mut j = brace;
        while j > 0 {
            j -= 1;
            // the constructor arguments of an anonymous class can hold a closure
            if self.is_punct(Some(j), b")")
                && let Some(open) = self.match_backward(j)
            {
                j = open;
                continue;
            }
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

    /// The "{" at i opens a property hook list: "{ get; set(int $x) {...} }".
    /// PHP-CS-Fixer's own detection misses a first hook with "final" or "&".
    pub fn opens_property_hooks(&self, i: usize, with_modifiers: bool) -> bool {
        let mut next = self.next_meaningful(i);
        let name = loop {
            let Some(j) = next else {
                return false;
            };
            if self.kind(j) == Kind::AttributeStart {
                let Some(end) = self.attribute_end(j) else {
                    return false;
                };
                next = self.next_meaningful(end);
            } else if with_modifiers
                && (self.is_keyword(next, b"final") || self.is_punct(next, b"&"))
            {
                next = self.next_meaningful(j);
            } else {
                break j;
            }
        };
        let t = self.at(name);
        if t.kind != Kind::Ident
            || !(t.value.eq_ignore_ascii_case(b"get") || t.value.eq_ignore_ascii_case(b"set"))
        {
            return false;
        }
        let after = self.next_meaningful(name);
        if self.is_punct(after, b"(") {
            let body = after
                .and_then(|open| self.match_forward(open))
                .and_then(|close| self.next_meaningful(close));
            return self.is_punct(body, b"{") || self.is_punct(body, b"=>");
        }
        self.is_punct(after, b"{") || self.is_punct(after, b";") || self.is_punct(after, b"=>")
    }

    /// The keyword that governs the "{" at i: a class-like, function or control
    /// one. None for a free block and for dynamic access like "$o->{$p}".
    pub fn brace_owner(&self, brace: usize) -> Option<usize> {
        let prev = self.prev_meaningful(brace).map(|p| self.at(p));
        if prev.is_some_and(|t| {
            t.is(Kind::Variable, b"$") || matches!(t.value.as_slice(), b"->" | b"?->" | b"::")
        }) {
            return None;
        }
        let mut j = brace;
        while j > 0 {
            j -= 1;
            let t = self.at(j);
            if t.kind == Kind::Punct {
                match t.value.as_slice() {
                    b")" => j = self.match_backward(j)?,
                    b";" | b"{" | b"}" => return None,
                    _ => {}
                }
            } else if t.kind == Kind::Keyword
                && matches!(
                    t.value.to_ascii_lowercase().as_slice(),
                    b"class"
                        | b"interface"
                        | b"trait"
                        | b"enum"
                        | b"function"
                        | b"if"
                        | b"elseif"
                        | b"else"
                        | b"for"
                        | b"foreach"
                        | b"while"
                        | b"do"
                        | b"switch"
                        | b"try"
                        | b"catch"
                        | b"finally"
                        | b"match"
                )
            {
                return Some(j);
            }
        }
        None
    }

    /// The token at i is a visibility, readonly, static or var keyword.
    pub fn is_property_modifier(&self, i: usize) -> bool {
        self.kind(i) == Kind::Keyword
            && matches!(
                self.at(i).value.to_ascii_lowercase().as_slice(),
                b"public"
                    | b"private"
                    | b"protected"
                    | b"readonly"
                    | b"static"
                    | b"var"
                    | b"public(set)"
                    | b"protected(set)"
                    | b"private(set)"
            )
    }

    /// The token at i can name a type: a class or a native type.
    pub fn is_type_name(&self, i: usize) -> bool {
        let t = self.at(i);
        t.kind == Kind::Ident || (t.kind == Kind::Keyword && t.names_native_type())
    }

    /// A type name, or "?", "\", "|" or "&" between them.
    pub fn is_type_part(&self, i: usize) -> bool {
        self.is_type_name(i)
            || (self.kind(i) == Kind::Punct
                && matches!(self.at(i).value.as_slice(), b"?" | b"\\" | b"|" | b"&"))
    }

    /// The token before the type that i is part of.
    pub fn before_type(&self, i: usize) -> Option<usize> {
        let mut prev = self.prev_non_whitespace(i);
        while let Some(p) = prev.filter(|&p| self.is_type_part(p)) {
            prev = self.prev_non_whitespace(p);
        }
        prev
    }

    /// The "(" at open groups an intersection in a union: "(A&B)|null".
    pub fn is_intersection_group(&self, open: usize) -> bool {
        if !self.is_punct(Some(open), b"(") {
            return false;
        }
        let Some(close) = self.match_forward(open) else {
            return false;
        };
        let is_name = |i: usize| self.is_type_name(i) || self.is_punct(Some(i), b"\\");
        let inner = open + 1..close;
        inner.clone().any(|i| self.is_punct(Some(i), b"&"))
            && inner
                .clone()
                .all(|i| self.at(i).is_trivia() || is_name(i) || self.is_punct(Some(i), b"&"))
            && self.prev_meaningful(close).is_some_and(is_name)
            && (self.is_punct(self.next_meaningful(close), b"|")
                || self.is_punct(self.prev_meaningful(open), b"|"))
    }

    /// The first and last token of the declared type with the "|" or "&" at glue,
    /// and what the type belongs to. None for an operator between values.
    pub fn declared_type(&self, glue: usize) -> Option<(usize, usize, TypeOwner)> {
        let mut first = glue;
        let before = loop {
            let p = self.prev_meaningful(first)?;
            if self.is_type_part(p) || self.is_intersection_group(p) {
                first = p;
            } else if self.is_punct(Some(p), b")")
                && let Some(open) = self.match_backward(p)
                && self.is_intersection_group(open)
            {
                first = open;
            } else {
                break p;
            }
        };
        let mut last = glue;
        let mut after = loop {
            let n = self.next_meaningful(last)?;
            let is_group_end = self.is_punct(Some(n), b")")
                && self
                    .match_backward(n)
                    .is_some_and(|open| self.is_intersection_group(open));
            if self.is_type_part(n) || self.is_intersection_group(n) || is_group_end {
                last = n;
            } else {
                break n;
            }
        };
        // the "&" of a by-reference parameter
        if self.is_punct(Some(last), b"&") {
            last = self.prev_meaningful(last)?;
        }
        if self.is_punct(Some(after), b"...") {
            after = self.next_meaningful(after)?;
        }
        // "static" is a modifier in "static null|int $a", but a type in "static|null"
        let mut has_modifier = self.is_property_modifier(before);
        if self.is_keyword(Some(first), b"static")
            && let Some(next) = self.next_meaningful(first)
            && !self.is_any_punct(Some(next), &[b"|", b"&"])
        {
            first = next;
            has_modifier = true;
        }
        if first >= glue || last <= glue {
            return None;
        }
        let is_listed = || {
            (self.is_any_punct(Some(before), &[b"(", b","])
                || self.kind(before) == Kind::AttributeEnd)
                && self.enclosing_parameter_list(first).is_some()
        };
        let owner = if self.is_punct(Some(before), b":") && self.is_return_type_colon(before) {
            TypeOwner::Return
        } else if self.is_punct(Some(before), b"(")
            && self.is_keyword(self.prev_meaningful(before), b"catch")
        {
            TypeOwner::Catch
        } else if self.is_keyword(Some(before), b"const") {
            TypeOwner::Constant
        } else if self.kind(after) == Kind::Variable && (has_modifier || is_listed()) {
            TypeOwner::Variable
        } else {
            return None;
        };
        Some((first, last, owner))
    }

    /// The "(" at i opens the parameters of a function, closure or arrow function.
    fn opens_parameter_list(&self, open: usize) -> bool {
        let Some(name) = self.prev_non_whitespace(open) else {
            return false;
        };
        if self.kind(name) != Kind::Ident {
            return self.is_keyword(Some(name), b"function") || self.is_keyword(Some(name), b"fn");
        }
        let mut before = self.prev_non_whitespace(name);
        if let Some(b) = before
            && self.is_punct(before, b"&")
        {
            before = self.prev_non_whitespace(b);
        }
        self.is_keyword(before, b"function")
    }

    /// The "(" of the parameter list i is directly in.
    pub fn enclosing_parameter_list(&self, i: usize) -> Option<usize> {
        let mut depth = 0;
        for j in (0..i).rev() {
            if self.kind(j) != Kind::Punct {
                continue;
            }
            match self.at(j).value.as_slice() {
                b")" => depth += 1,
                b"(" if depth == 0 => return self.opens_parameter_list(j).then_some(j),
                b"(" => depth -= 1,
                b"{" | b"}" | b";" if depth == 0 => return None,
                _ => {}
            }
        }
        None
    }

    /// The ":" at i follows the parameter list of a function, or the "use (...)"
    /// of a closure.
    pub fn is_return_type_colon(&self, i: usize) -> bool {
        let open_before = |i: usize| {
            self.prev_meaningful(i)
                .filter(|&close| self.is_punct(Some(close), b")"))
                .and_then(|close| self.match_backward(close))
        };
        let Some(open) = open_before(i) else {
            return false;
        };
        let parameters = match self.prev_meaningful(open) {
            Some(p) if self.is_keyword(Some(p), b"use") => open_before(p),
            _ => Some(open),
        };
        parameters.is_some_and(|open| self.opens_parameter_list(open))
    }

    /// The ":" at i precedes the type of an enum: "enum Suit: string".
    pub fn is_enum_type_colon(&self, i: usize) -> bool {
        self.prev_meaningful(i)
            .filter(|&name| self.kind(name) == Kind::Ident)
            .is_some_and(|name| self.is_keyword(self.prev_meaningful(name), b"enum"))
    }

    /// Tokens::clearTokenAndMergeSurroundingWhitespace
    pub fn remove_and_merge_space(&mut self, i: usize) {
        self.remove_at(i);
        if i > 0
            && i < self.len()
            && self.kind(i - 1) == Kind::Whitespace
            && self.kind(i) == Kind::Whitespace
        {
            let merged = [self.at(i - 1).value.as_slice(), &self.at(i).value].concat();
            self.set_value(i - 1, merged);
            self.remove_at(i);
        }
    }

    /// The ":" at i follows the name of an argument: "f(name: 1)".
    pub fn is_named_argument_colon(&self, i: usize) -> bool {
        if !self.is_punct(Some(i), b":") {
            return false;
        }
        let name = self
            .prev_meaningful(i)
            .filter(|&p| matches!(self.kind(p), Kind::Ident | Kind::Keyword));
        let before = name.and_then(|n| self.prev_meaningful(n));
        self.is_punct(before, b",") || self.is_punct(before, b"(")
    }

    /// A comment stands in from..=to.
    pub fn has_comment(&self, from: usize, to: usize) -> bool {
        self.tokens()[from..=to].iter().any(|t| t.is_comment())
    }

    /// Empties the token at i, so that other indexes stay valid.
    pub fn clear(&mut self, i: usize) {
        self.set(i, Token::new(Kind::Whitespace, b""));
    }

    /// Like remove_and_merge_space, but only clears tokens.
    pub fn clear_and_merge_space(&mut self, i: usize) {
        self.clear(i);
        let is_filled = |j: &usize| !self.at(*j).value.is_empty();
        let next = (i + 1..self.len()).find(is_filled);
        let prev = (0..i).rev().find(is_filled);
        let Some(next) = next.filter(|&n| self.kind(n) == Kind::Whitespace) else {
            return;
        };
        let space = self.at(next).value.to_vec();
        match prev.filter(|&p| self.kind(p) == Kind::Whitespace) {
            Some(p) => {
                let merged = [self.at(p).value.as_slice(), &space].concat();
                self.set_value(p, merged);
            }
            None => self.set(
                prev.map_or(0, |p| p + 1),
                Token::new(Kind::Whitespace, space),
            ),
        }
        self.clear(next);
    }

    /// The "do" that the while at i belongs to.
    pub fn do_of_while(&self, i: usize) -> Option<usize> {
        let close = self.prev_meaningful(i)?;
        let open = self.match_backward(close)?;
        self.prev_meaningful(open)
            .filter(|&p| self.is_punct(Some(close), b"}") && self.is_keyword(Some(p), b"do"))
    }

    /// The class at i is "new class", also with attributes or readonly.
    pub fn is_anonymous_class(&self, i: usize) -> bool {
        let mut prev = self.prev_meaningful(i);
        while let Some(p) = prev {
            if let Some(start) = self.attribute_start_of(p) {
                prev = self.prev_meaningful(start);
            } else if self.is_keyword(prev, b"readonly") {
                prev = self.prev_meaningful(p);
            } else {
                break;
            }
        }
        self.is_keyword(Some(i), b"class") && self.is_keyword(prev, b"new")
    }

    /// The whitespace at i, without the blank or line break that PHP lexes as part
    /// of the "<?php" before it.
    pub fn space_after_tag(&self, i: usize) -> &[u8] {
        let v = self.at(i).value.as_slice();
        if i == 0 || self.kind(i - 1) != Kind::OpenTag || self.at(i - 1).value == b"<?=" {
            v
        } else if v.starts_with(b"\r\n") {
            &v[2..]
        } else {
            &v[v.len().min(1)..]
        }
    }

    /// Makes the space at i one blank, or adds it there.
    pub fn ensure_blank_at(&mut self, i: usize) -> bool {
        if i < self.len() && self.kind(i) == Kind::Whitespace {
            if self.at(i).value == b" " {
                return false;
            }
            self.set_value(i, b" ");
        } else {
            self.insert_at(i, Token::new(Kind::Whitespace, b" "));
        }
        true
    }

    /// The "{" at i opens a block: not the one of "$a->{$b}", "${$a}", a group
    /// import or property hooks.
    pub fn is_block_open(&self, i: usize) -> bool {
        self.is_punct(Some(i), b"{")
            && !self.prev_meaningful(i).is_some_and(|p| {
                self.at(p).is(Kind::Variable, b"$")
                    || self.is_any_punct(Some(p), &[b"->", b"?->", b"::", b"\\"])
            })
            && !self.opens_property_hooks(i, false)
    }

    /// Gives each tag the line break or blank that PHP lexes as part of it, so
    /// that merging whitespace leaves it alone. Undone by unfold_tag_space.
    pub fn fold_tag_space(&mut self) {
        for i in (1..self.len()).rev() {
            let v = &self.at(i).value;
            let line_break = if v.starts_with(b"\r\n") {
                2
            } else {
                usize::from(matches!(v.first(), Some(b'\n' | b'\r')))
            };
            let tag = self.at(i - 1);
            let len = match (tag.kind, self.kind(i)) {
                (Kind::OpenTag, Kind::Whitespace) if tag.value != b"<?=" => line_break.max(1),
                (Kind::CloseTag, Kind::InlineHtml) => line_break,
                _ => 0,
            };
            if len == 0 {
                continue;
            }
            let folded = [tag.value.as_slice(), &v[..len]].concat();
            let rest = v[len..].to_vec();
            self.set_value(i - 1, folded);
            if rest.is_empty() {
                self.remove_at(i);
            } else {
                self.set_value(i, rest);
            }
        }
    }

    pub fn unfold_tag_space(&mut self) {
        for i in (0..self.len()).rev() {
            let t = self.at(i);
            let kind = match t.kind {
                Kind::OpenTag => Kind::Whitespace,
                Kind::CloseTag => Kind::InlineHtml,
                Kind::Whitespace => {
                    if i + 1 < self.len() && self.kind(i + 1) == Kind::Whitespace {
                        let merged = [t.value.as_slice(), &self.at(i + 1).value].concat();
                        self.set_value(i, merged);
                        self.remove_at(i + 1);
                    }
                    continue;
                }
                _ => continue,
            };
            let is_space = |c: &u8| matches!(c, b' ' | b'\t' | b'\r' | b'\n');
            let len = t
                .value
                .iter()
                .rposition(|c| !is_space(c))
                .map_or(0, |p| p + 1);
            if len == t.value.len() {
                continue;
            }
            let (tag, space) = t.value.split_at(len);
            let (tag, mut space) = (tag.to_vec(), space.to_vec());
            self.set_value(i, tag);
            if i + 1 < self.len() && self.kind(i + 1) == kind {
                space.extend_from_slice(&self.at(i + 1).value);
                self.set_value(i + 1, space);
            } else {
                self.insert_at(i + 1, Token::new(kind, space));
            }
        }
    }

    /// Indentation of the line the token at i is on.
    pub fn detect_indent(&self, i: usize) -> Vec<u8> {
        for j in (0..i).rev().filter(|&j| self.kind(j) == Kind::Whitespace) {
            let v = &self.at(j).value;
            // PHP lexes the first blank or line break as part of "<?php"
            let after_tag = j > 0 && self.at(j - 1).value.eq_ignore_ascii_case(b"<?php");
            let tag_len = match after_tag {
                true if v.starts_with(b"\r\n") => 2,
                true => 1,
                false => 0,
            };
            let space = &v[tag_len..];
            if let Some(br) = space.iter().rposition(|&c| c == b'\n') {
                return space[br + 1..].to_vec();
            }
            if !space.is_empty() && v[..tag_len].ends_with(b"\n") {
                return space.to_vec();
            }
        }
        Vec::new()
    }

    /// Swaps start..=end for the same tokens in another order, unless a line
    /// comment would then hide the code after it.
    pub fn replace_reordered(&mut self, start: usize, end: usize, tokens: Vec<Token>) -> bool {
        let next = self.tokens().get(end + 1);
        let ends_line = |t: &Token| {
            t.kind == Kind::CloseTag || t.value.starts_with(b"\n") || t.value.starts_with(b"\r")
        };
        let hides_code = tokens
            .iter()
            .enumerate()
            .filter(|(_, t)| t.is_line_comment())
            .any(|(k, _)| !tokens.get(k + 1).or(next).is_none_or(ends_line));
        if hides_code {
            return false;
        }
        self.replace_range(start, end, tokens);
        true
    }
}
