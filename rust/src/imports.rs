//! Use statements and what refers to the names they import. Ports
//! NoUnusedImportsFixer with the analyzers it uses.
//!
//! Removed tokens are cleared in place, so indexes stay valid.

use std::collections::HashSet;

use crate::calls::is_attribute;
use crate::rules::{is_nullable_type, is_type_colon};
use crate::stream::Stream;
use crate::text::trim_space;
use crate::token::{Kind, Token};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ImportKind {
    Class,
    Function,
    Const,
}

/// One imported name.
pub struct Import {
    kind: ImportKind,
    full: Vec<u8>,
    short: Vec<u8>,
    is_aliased: bool,
    /// "use" and ";" or "?>" of the statement
    pub start: usize,
    pub end: usize,
    /// First and last token of the name, when the statement has several.
    item: Option<(usize, usize)>,
}

impl Import {
    /// The full name, when the import is of a class with this short name.
    pub fn class_named(&self, short: &[u8]) -> Option<&[u8]> {
        let is_found = self.kind == ImportKind::Class && self.short.eq_ignore_ascii_case(short);
        is_found.then_some(&self.full)
    }

    /// The full and the short name, when it is of a class.
    pub fn class(&self) -> Option<(&[u8], &[u8])> {
        let full = self.full.strip_prefix(b"\\").unwrap_or(&self.full);
        (self.kind == ImportKind::Class).then_some((full, &self.short))
    }

    /// The short name, when it is of a constant.
    pub fn constant(&self) -> Option<&[u8]> {
        (self.kind == ImportKind::Const).then_some(&self.short)
    }

    /// The name without a leading "\\".
    pub fn full_name(&self) -> &[u8] {
        self.full.strip_prefix(b"\\").unwrap_or(&self.full)
    }

    /// The name is of the namespace itself, so the import does nothing.
    pub fn is_in(&self, namespace: &Namespace) -> bool {
        let full = self.full.strip_prefix(b"\\").unwrap_or(&self.full);
        !self.is_aliased
            && full
                .strip_prefix(namespace.name.as_slice())
                .and_then(|rest| rest.strip_prefix(b"\\"))
                .is_some_and(|rest| !rest.contains(&b'\\'))
    }
}

/// A namespace declaration and the last token in it.
pub struct Namespace {
    name: Vec<u8>,
    pub start: usize,
    pub end: usize,
}

impl Namespace {
    pub fn name(&self) -> &[u8] {
        &self.name
    }
}

/// The namespaces of the file, or the file as one namespace without a name.
pub fn namespaces(s: &Stream) -> Vec<Namespace> {
    let mut out = Vec::new();
    let mut i = 1;
    while i < s.len() {
        if !is_namespace_keyword(s, Some(i)) {
            i += 1;
            continue;
        }
        let Some(name_end) = (i + 1..s.len()).find(|&j| s.is_any_punct(Some(j), &[b";", b"{"]))
        else {
            break;
        };
        let end = if s.is_punct(Some(name_end), b"{") {
            s.match_forward(name_end)
        } else {
            (name_end + 1..s.len())
                .find(|&j| is_namespace_keyword(s, Some(j)))
                .map(|next| next - 1)
        };
        let end = end.unwrap_or(s.len() - 1);
        let name: Vec<&[u8]> = s.tokens()[i + 1..name_end]
            .iter()
            .map(|t| t.value.as_slice())
            .collect();
        out.push(Namespace {
            name: trim_space(&name.concat()).to_vec(),
            start: i,
            end,
        });
        i = end + 1;
    }
    let has_php = || {
        s.tokens()
            .iter()
            .any(|t| t.kind == Kind::OpenTag && t.value != b"<?=")
    };
    if out.is_empty() && has_php() {
        out.push(Namespace {
            name: Vec::new(),
            start: usize::from(s.kind(0) == Kind::InlineHtml),
            end: s.len() - 1,
        });
    }
    out
}

/// A name with its namespace and alias.
struct Name {
    full: Vec<u8>,
    short: Vec<u8>,
    is_aliased: bool,
    /// The token after it: ",", ";", "?>" or a brace of a group.
    after: Option<usize>,
}

pub struct Imports {
    uses: HashSet<usize>,
    trait_uses: HashSet<usize>,
    group_braces: HashSet<usize>,
}

impl Imports {
    pub fn find(s: &Stream) -> Self {
        let mut found = Imports {
            uses: HashSet::new(),
            trait_uses: HashSet::new(),
            group_braces: HashSet::new(),
        };
        for i in (0..s.len()).filter(|&i| s.is_keyword(Some(i), b"use")) {
            if s.is_punct(s.next_meaningful(i), b"(") {
                continue;
            }
            if s.in_class_like_body(i) {
                found.trait_uses.insert(i);
                continue;
            }
            found.uses.insert(i);
            for j in i + 1..statement_end(s, i).unwrap_or(i) {
                if s.is_punct(Some(j), b"{")
                    && let Some(close) = s.match_forward(j)
                {
                    found.group_braces.extend([j, close]);
                }
            }
        }
        found
    }

    fn is_use(&self, s: &Stream, i: Option<usize>) -> bool {
        s.is_keyword(i, b"use") && i.is_some_and(|i| self.uses.contains(&i))
    }

    fn opens_group(&self, s: &Stream, i: Option<usize>) -> bool {
        s.is_punct(i, b"{") && i.is_some_and(|i| self.group_braces.contains(&i))
    }

    fn closes_group(&self, s: &Stream, i: Option<usize>) -> bool {
        s.is_punct(i, b"}") && i.is_some_and(|i| self.group_braces.contains(&i))
    }

    /// Every imported name, in source order.
    pub fn parse(&self, s: &Stream) -> Vec<Import> {
        let mut uses: Vec<usize> = self.uses.iter().copied().collect();
        uses.sort_unstable();
        let mut out = Vec::new();
        for start in uses {
            if let Some(end) = statement_end(s, start) {
                self.parse_statement(s, start, end, &mut out);
            }
        }
        out
    }

    fn parse_statement(&self, s: &Stream, start: usize, end: usize, out: &mut Vec<Import>) {
        let first = s.next_meaningful(start);
        let kind = if s.is_keyword(first, b"function") {
            ImportKind::Function
        } else if s.is_keyword(first, b"const") {
            ImportKind::Const
        } else {
            ImportKind::Class
        };
        let is_multi =
            (start + 1..end).any(|j| s.is_punct(Some(j), b",") || self.opens_group(s, Some(j)));
        let mut add = |name: Name, item: Option<(usize, usize)>| {
            if !name.short.is_empty() {
                out.push(Import {
                    kind,
                    full: name.full,
                    short: name.short,
                    is_aliased: name.is_aliased,
                    start,
                    end,
                    item,
                });
            }
        };
        let mut next =
            (start + 1..end).find(|&j| is_name(s, Some(j)) || s.is_punct(Some(j), b"\\"));
        while let Some(i) = next.filter(|&i| i <= end) {
            let name = self.name_at(s, i);
            let mut at = i;
            if let Some(open) = name.after.filter(|&after| self.opens_group(s, Some(after))) {
                at = open;
                let close = s.match_forward(open).unwrap_or(open);
                while at < close {
                    let Some(item) = s
                        .next_meaningful(at)
                        .filter(|&item| !self.closes_group(s, Some(item)))
                    else {
                        break; // after a trailing comma
                    };
                    let mut name_in_group = self.name_at(s, item);
                    let Some(after) = name_in_group.after else {
                        break;
                    };
                    name_in_group.full = [name.full.as_slice(), &name_in_group.full].concat();
                    let last = s.prev_meaningful(after).unwrap_or(item);
                    add(name_in_group, Some((item, last)));
                    at = after;
                }
            } else if let Some(after) = name
                .after
                .filter(|&after| !self.closes_group(s, Some(after)))
            {
                let last = s.prev_meaningful(after).unwrap_or(i);
                if !self.closes_group(s, Some(last)) {
                    add(name, is_multi.then_some((i, last)));
                }
                at = after;
            }
            next = s.next_meaningful(at);
        }
    }

    fn name_at(&self, s: &Stream, i: usize) -> Name {
        let mut name = Name {
            full: Vec::new(),
            short: Vec::new(),
            is_aliased: false,
            after: None,
        };
        let mut next = Some(i);
        while let Some(i) = next {
            if is_name(s, next) {
                name.short = s.at(i).value.to_vec();
                if !name.is_aliased {
                    name.full.extend_from_slice(&name.short);
                }
            } else if s.is_punct(next, b"\\") {
                name.full.push(b'\\');
            } else if s.is_keyword(next, b"as") {
                name.is_aliased = true;
            } else if s.is_any_punct(next, &[b",", b";"])
                || self.opens_group(s, next)
                || self.closes_group(s, next)
                || s.kind(i) == Kind::CloseTag
            {
                name.after = next;
                break;
            }
            next = s.next_meaningful(i);
        }
        name
    }

    /// The namespace refers to the import outside the use statements in all.
    pub fn is_used(
        &self,
        s: &Stream,
        namespace: &Namespace,
        import: &Import,
        all: &[&Import],
    ) -> bool {
        let mut statements = all.iter().peekable();
        let mut in_attribute = false;
        let mut i = namespace.start;
        while i <= namespace.end {
            while statements.next_if(|other| other.start < i).is_some() {}
            let t = s.at(i);
            if let Some(statement) = statements.peek().filter(|other| other.start == i) {
                i = statement.end;
            } else if t.kind == Kind::AttributeStart {
                in_attribute = true;
            } else if t.kind == Kind::AttributeEnd {
                in_attribute = false;
            } else if t.is_comment() {
                if mentions(&t.value, &import.short) {
                    return true;
                }
            } else if !t.value.eq_ignore_ascii_case(&import.short) {
                // another token
            } else if is_name(s, Some(i)) {
                let prev = s.prev_meaningful(i);
                if is_namespace_keyword(s, prev) {
                    let name_end = (i + 1..s.len()).find(|&j| {
                        s.is_any_punct(Some(j), &[b";", b"{"]) || s.kind(j) == Kind::CloseTag
                    });
                    let Some(name_end) = name_end else {
                        return false;
                    };
                    i = name_end;
                } else if self.refers_to(s, i, import.kind, in_attribute) {
                    return true;
                }
            } else if import.kind == ImportKind::Class
                && t.kind == Kind::Keyword
                && keyword_names_class(s, i)
            {
                return true;
            }
            i += 1;
        }
        false
    }

    /// The unqualified name at i is used as a name of the kind.
    fn refers_to(&self, s: &Stream, i: usize, kind: ImportKind, in_attribute: bool) -> bool {
        let prev = s.prev_meaningful(i);
        let next = s.next_meaningful(i);
        if s.is_any_punct(prev, &[b"\\", b"::", b"->", b"?->"])
            || s.is_keyword(prev, b"function")
            || (s.is_keyword(prev, b"const") && s.is_punct(next, b"="))
        {
            return false;
        }
        if in_attribute {
            return true;
        }
        if ends_goto_label(s, next) {
            return false;
        }
        let used_as = if self.is_constant(s, i) {
            ImportKind::Const
        } else if s.is_punct(next, b"(") && !s.is_keyword(prev, b"new") {
            ImportKind::Function
        } else {
            ImportKind::Class
        };
        used_as == kind
    }

    /// The name at i is the one of a constant that is read.
    pub fn is_constant_invocation(&self, s: &Stream, i: usize) -> bool {
        is_name(s, Some(i))
            && !s.is_any_punct(s.prev_meaningful(i), &[b"::", b"->", b"?->"])
            && !ends_goto_label(s, s.next_meaningful(i))
            && !is_attribute(s, i)
            && self.is_constant(s, i)
    }

    /// TokensAnalyzer::isConstantInvocation
    fn is_constant(&self, s: &Stream, i: usize) -> bool {
        let next = s.next_meaningful(i);
        if s.is_any_punct(next, &[b"(", b"{", b"::", b"...", b"\\"])
            || next.is_some_and(|n| s.kind(n) == Kind::Variable)
            || joins_types(s, next)
        {
            return false;
        }
        let mut prev = s.prev_meaningful(i);
        if s.is_keyword(next, b"as") && !s.is_punct(prev, b"(") {
            return false;
        }
        if s.is_any_keyword(
            prev,
            &[
                b"class",
                b"interface",
                b"trait",
                b"enum",
                b"as",
                b"const",
                b"function",
                b"goto",
            ],
        ) || self.opens_group(s, prev)
            || precedes_type(s, prev)
        {
            return false;
        }
        if s.is_keyword(prev, b"case") {
            let owner = (0..i)
                .rev()
                .find(|&j| s.is_any_keyword(Some(j), &[b"switch", b"enum"]));
            if s.is_keyword(owner, b"enum") {
                return false;
            }
        }
        while is_namespace_operator(s, prev)
            || s.is_punct(prev, b"\\")
            || is_name(s, prev)
            || is_array_type(s, prev)
        {
            prev = prev.and_then(|p| s.prev_meaningful(p));
        }
        let follows_type_keyword = s.is_any_keyword(
            prev,
            &[
                b"extends",
                b"implements",
                b"instanceof",
                b"insteadof",
                b"namespace",
                b"new",
                b"const",
            ],
        );
        if follows_type_keyword
            || self.starts_use(s, prev)
            || precedes_type(s, prev)
            || prev.is_some_and(|p| s.is_punct(prev, b"?") && is_nullable_type(s, p))
            || closes_type_group(s, prev)
        {
            return false;
        }
        if s.is_punct(next, b"&")
            && next
                .and_then(|n| s.next_meaningful(n))
                .is_some_and(|n| s.kind(n) == Kind::Variable)
        {
            let before = (0..prev.unwrap_or(0)).rev().find(|&j| {
                s.is_any_punct(Some(j), &[b";", b"{", b"}"])
                    || s.is_keyword(Some(j), b"function")
                    || s.kind(j) == Kind::OpenTag
            });
            if s.is_keyword(before, b"function") {
                return false;
            }
        }
        if s.is_punct(prev, b",") && self.is_in_name_list(s, prev) {
            return false;
        }
        if s.is_punct(prev, b"[")
            && s.is_punct(next, b"]")
            && let Some(after) = next.and_then(|n| s.next_meaningful(n))
        {
            let t = s.at(after);
            if t.kind == Kind::Variable || (t.kind == Kind::String && !t.value.starts_with(b"}")) {
                return false;
            }
        }
        while is_namespace_operator(s, prev)
            || s.is_punct(prev, b"\\")
            || is_name(s, prev)
            || (s.is_punct(prev, b"|") && joins_types(s, prev))
        {
            prev = prev.and_then(|p| s.prev_meaningful(p));
        }
        let before = prev.and_then(|p| s.prev_meaningful(p));
        !(s.is_punct(prev, b"(") && s.is_keyword(before, b"catch"))
    }

    fn starts_use(&self, s: &Stream, i: Option<usize>) -> bool {
        self.is_use(s, i) || i.is_some_and(|i| self.trait_uses.contains(&i))
    }

    /// The comma is in the names of an extends, implements or use.
    fn is_in_name_list(&self, s: &Stream, comma: Option<usize>) -> bool {
        let mut i = comma;
        while s.is_any_punct(i, &[b",", b"\\"])
            || s.is_keyword(i, b"as")
            || is_namespace_operator(s, i)
            || is_name(s, i)
        {
            i = i.and_then(|i| s.prev_meaningful(i));
        }
        s.is_any_keyword(i, &[b"extends", b"implements"])
            || self.opens_group(s, i)
            || self.starts_use(s, i)
    }

    /// NoUnusedImportsFixer::removeUseDeclaration. With whole, removes the
    /// statement even when it holds several names.
    pub fn remove(&self, s: &mut Stream, import: &Import, whole: bool) {
        let item = import.item.filter(|_| !whole);
        let (start, last) = item.unwrap_or((
            import.start,
            if import.item.is_some() || whole {
                import.end
            } else {
                import.end - 1
            },
        ));
        for i in (start..=last).rev() {
            if s.at(i).is_comment() {
                continue;
            }
            if s.kind(i) != Kind::Whitespace || !s.at(i).value.contains(&b'\n') {
                s.clear(i);
            } else if s
                .prev_non_whitespace(i)
                .is_some_and(|p| s.at(p).is_comment())
            {
                let v = &s.at(i).value;
                let line_break = v.iter().rposition(|&c| c == b'\n').unwrap_or(0);
                let v = v[line_break..].to_vec();
                set_space(s, i, v);
            } else {
                s.clear_and_merge_space(i);
            }
        }
        if let Some(item) = item {
            self.clean_up_after_item(s, import, item);
            return;
        }
        if s.is_punct(Some(import.end), b";") {
            s.clear(import.end);
        }
        clean_up_line_breaks(s, import);
    }

    fn clean_up_after_item(&self, s: &mut Stream, import: &Import, item: (usize, usize)) {
        let (Some(before), Some(after)) = (s.prev_meaningful(item.0), s.next_meaningful(item.1))
        else {
            return;
        };
        let shares_line = self.find_line_break(s, after, Direction::Back).1
            || self.find_line_break(s, after, Direction::Forward).1;
        let comma = [after, before]
            .into_iter()
            .find(|&i| s.is_punct(Some(i), b","));
        match comma {
            Some(comma) if shares_line => s.clear_and_merge_space(comma),
            Some(comma) => s.clear(comma),
            None => {}
        }
        for i in before..=after {
            let t = s.at(i);
            let is_blank = t.kind == Kind::Whitespace && t.value.iter().all(|&c| c == b' ');
            if !is_blank || t.value.is_empty() {
                continue;
            }
            let next = s.next_meaningful(i);
            let is_at_end = s.is_any_punct(next, &[b",", b";"]) || self.closes_group(s, next);
            if is_at_end || self.opens_group(s, s.prev_meaningful(i)) {
                s.clear(i);
            } else {
                s.set_value(i, b" ");
            }
        }
        let (line_start, has_before) = self.find_line_break(s, item.0, Direction::Back);
        let (line_end, has_after) = self.find_line_break(s, item.1, Direction::Forward);
        if let (Some(line_start), Some(line_end)) = (line_start, line_end)
            && !has_before
            && !has_after
        {
            (line_start..line_end).for_each(|i| s.clear(i));
        }
        self.remove_empty_statement(s, import);
    }

    fn remove_empty_statement(&self, s: &mut Stream, import: &Import) {
        let close = (import.start + 1..import.end)
            .rev()
            .find(|&j| self.closes_group(s, Some(j)));
        if close.is_some_and(|close| self.opens_group(s, s.prev_meaningful(close))) {
            self.remove(s, import, true);
        }
        let last = s.prev_meaningful(import.end);
        if self.is_use(s, last) || s.is_any_keyword(last, &[b"function", b"const"]) {
            self.remove(s, import, true);
        }
    }

    /// The whitespace that breaks the line in the direction, and whether
    /// something else stands before it. Lone commas and the like do not count.
    fn find_line_break(
        &self,
        s: &Stream,
        from: usize,
        direction: Direction,
    ) -> (Option<usize>, bool) {
        let mut has_content = false;
        let mut is_break = |&i: &usize| {
            let t = s.at(i);
            if t.kind == Kind::Whitespace {
                return t.value.starts_with(b"\n");
            }
            has_content |= t.kind != Kind::Punct
                || t.value.len() > 1
                || t.value == b"\\"
                || self.group_braces.contains(&i);
            false
        };
        let found = match direction {
            Direction::Back => (0..from).rev().find(&mut is_break),
            Direction::Forward => (from + 1..s.len()).find(&mut is_break),
        };
        (found, has_content)
    }
}

#[derive(Clone, Copy)]
enum Direction {
    Back,
    Forward,
}

fn statement_end(s: &Stream, start: usize) -> Option<usize> {
    (start + 1..s.len()).find(|&j| s.is_punct(Some(j), b";") || s.kind(j) == Kind::CloseTag)
}

fn set_space(s: &mut Stream, i: usize, v: Vec<u8>) {
    s.set(i, Token::new(Kind::Whitespace, v));
}

/// NoUnusedImportsFixer::cleanUpSurroundingNewLines
fn clean_up_line_breaks(s: &mut Stream, import: &Import) {
    let trim_start = |v: &[u8]| {
        let start = v.iter().take_while(|c| matches!(c, b' ' | b'\t')).count();
        v[start..].to_vec()
    };
    let prev = import.start - 1;
    if s.kind(prev) == Kind::Whitespace {
        let v = &s.at(prev).value;
        let end = v
            .iter()
            .rposition(|c| !matches!(c, b' ' | b'\t'))
            .map_or(0, |p| p + 1);
        let v = v[..end].to_vec();
        set_space(s, prev, v);
    }
    let next = (import.end + 1..s.len()).find(|&j| !s.at(j).value.is_empty());
    let Some(next) = next.filter(|&n| s.kind(n) == Kind::Whitespace) else {
        return;
    };
    let mut v = trim_start(&s.at(next).value);
    let line_break = if v.starts_with(b"\r\n") {
        2
    } else {
        usize::from(v.starts_with(b"\n"))
    };
    v.drain(..line_break);
    if s.kind(prev) == Kind::Whitespace {
        v = [s.at(prev).value.as_slice(), &v].concat();
        s.clear(prev);
    }
    set_space(s, next, v);
}

/// The comment holds the name as a word of its own, in any case.
fn mentions(comment: &[u8], name: &[u8]) -> bool {
    let is_word = |c: u8| c == b'_' || c.is_ascii_alphanumeric();
    comment.windows(name.len()).enumerate().any(|(i, part)| {
        part.eq_ignore_ascii_case(name)
            && !i
                .checked_sub(1)
                .is_some_and(|p| is_word(comment[p]) || matches!(comment[p], b'$' | b'\\'))
            && !comment.get(i + name.len()).is_some_and(|&c| is_word(c))
    })
}

/// A name in PHP's eyes: not "Foo::class", "namespace\" or a named argument.
fn is_name(s: &Stream, i: Option<usize>) -> bool {
    let Some(i) = i.filter(|&i| s.kind(i) == Kind::Ident) else {
        return false;
    };
    let v = &s.at(i).value;
    let next = s.next_meaningful(i);
    !(v.eq_ignore_ascii_case(b"namespace") && s.is_punct(next, b"\\"))
        && !(v.eq_ignore_ascii_case(b"class") && s.is_punct(s.prev_meaningful(i), b"::"))
        && !next.is_some_and(|n| s.is_named_argument_colon(n))
}

/// The "namespace" of "namespace\foo()"
fn is_namespace_operator(s: &Stream, i: Option<usize>) -> bool {
    i.is_some_and(|i| {
        s.at(i).value.eq_ignore_ascii_case(b"namespace") && s.is_punct(s.next_meaningful(i), b"\\")
    })
}

fn is_namespace_keyword(s: &Stream, i: Option<usize>) -> bool {
    s.is_keyword(i, b"namespace")
        && !is_namespace_operator(s, i)
        && !s.is_any_punct(
            i.and_then(|i| s.prev_meaningful(i)),
            &[b"->", b"?->", b"::"],
        )
}

/// An imported class can be named like a keyword: "use PhpParser\Node\Expr\Match_ as Match".
fn keyword_names_class(s: &Stream, i: usize) -> bool {
    let prev = s.prev_non_whitespace(i);
    let next = s.next_non_whitespace(i);
    s.is_any_keyword(prev, &[b"extends", b"implements", b"new", b"instanceof"])
        || s.is_any_punct(prev, &[b"(", b",", b":", b"|", b"&", b"?"])
        || s.is_punct(next, b"::")
        || next.is_some_and(|n| s.kind(n) == Kind::Variable)
}

fn ends_goto_label(s: &Stream, colon: Option<usize>) -> bool {
    let name = colon
        .filter(|_| s.is_punct(colon, b":"))
        .and_then(|colon| s.prev_meaningful(colon));
    let before = name.and_then(|name| s.prev_meaningful(name));
    is_name(s, name)
        && (s.is_any_punct(before, &[b":", b";", b"{", b"}"])
            || before.is_some_and(|p| s.kind(p) == Kind::OpenTag))
}

fn is_array_type(s: &Stream, i: Option<usize>) -> bool {
    s.is_keyword(i, b"array") && !s.is_punct(i.and_then(|i| s.next_meaningful(i)), b"(")
}

/// A return type's ":" or a "|" or "&" between types.
fn precedes_type(s: &Stream, i: Option<usize>) -> bool {
    joins_types(s, i) || i.is_some_and(|colon| s.is_punct(i, b":") && is_type_colon(s, colon))
}

/// The "&" of "function &foo()"
fn returns_reference(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"&") && s.is_any_keyword(s.prev_meaningful(i), &[b"function", b"fn"])
}

/// The "|" or "&" at i joins two types.
pub(crate) fn joins_types(s: &Stream, i: Option<usize>) -> bool {
    let Some(i) = i else {
        return false;
    };
    if s.is_punct(Some(i), b"&") {
        let next = s.next_meaningful(i);
        if returns_reference(s, i)
            || s.is_punct(next, b"...")
            || next.is_some_and(|n| s.kind(n) == Kind::Variable)
        {
            return false;
        }
    } else if !s.is_punct(Some(i), b"|") {
        return false;
    }
    let is_type_part = |j: usize| {
        s.at(j).is_trivia()
            || s.is_any_punct(Some(j), &[b"|", b"&", b"(", b")", b"\\"])
            || s.is_any_keyword(Some(j), &[b"callable", b"static"])
            || is_name(s, Some(j))
            || is_array_type(s, Some(j))
    };
    let before = (0..i).rev().find(|&j| !is_type_part(j));
    if s.is_any_keyword(before, &[b"catch", b"const"])
        || before.is_some_and(|p| s.is_punct(before, b":") && is_type_colon(s, p))
    {
        return true;
    }
    let Some(after) = (i + 1..s.len()).find(|&j| !is_type_part(j)) else {
        return false;
    };
    if s.kind(after) != Kind::Variable {
        return s.is_punct(Some(after), b"...");
    }
    let last = s.prev_meaningful(after);
    if s.is_punct(last, b"&") {
        let scope = (0..i).rev().find(|&j| {
            s.is_any_punct(Some(j), &[b"{", b"}", b";"])
                || s.kind(j) == Kind::CloseTag
                || s.is_any_keyword(Some(j), &[b"fn", b"function"])
        });
        return s.is_any_keyword(scope, &[b"fn", b"function"]);
    }
    s.is_any_punct(last, &[b")", b"\\"])
        || s.is_any_keyword(last, &[b"callable", b"static"])
        || is_name(s, last)
        || is_array_type(s, last)
}

/// The ")" of a type like "(A&B)|C"
fn closes_type_group(s: &Stream, i: Option<usize>) -> bool {
    let Some(close) = i.filter(|_| s.is_punct(i, b")")) else {
        return false;
    };
    let joins = |j: Option<usize>| s.is_punct(j, b"|") && joins_types(s, j);
    joins(s.next_meaningful(close))
        || joins(
            s.match_backward(close)
                .and_then(|open| s.prev_meaningful(open)),
        )
}

/// The full name of a type in a doc comment or code at the token.
pub fn resolve(s: &Stream, at: usize, name: &[u8]) -> Vec<u8> {
    match name {
        b"integer" => return b"int".to_vec(),
        b"boolean" => return b"bool".to_vec(),
        b"int" | b"false" | b"float" | b"string" | b"bool" | b"callable" | b"self" | b"array"
        | b"iterable" | b"void" | b"never" => return name.to_vec(),
        [b'\\', ..] => return name.to_vec(),
        _ => {}
    }
    let namespaces = namespaces(s);
    let namespace = namespaces.iter().rfind(|namespace| namespace.start <= at);
    let start = namespace.map_or(0, |namespace| namespace.start);
    let first = name.split(|&c| c == b'\\').next().unwrap_or(name);
    let imports = Imports::find(s).parse(s);
    let import = imports
        .iter()
        .filter(|import| (start..at).contains(&import.start))
        .find_map(|import| import.class_named(first));
    if let Some(full) = import {
        let full = full.strip_prefix(b"\\").unwrap_or(full);
        return [b"\\", full, &name[first.len()..]].concat();
    }
    let namespace = namespace.map_or(&b""[..], |namespace| namespace.name());
    let separator: &[u8] = if namespace.is_empty() { b"" } else { b"\\" };
    [b"\\", namespace, separator, name].concat()
}
