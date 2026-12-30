use super::operator_linebreak::opens_alternative_block;
use crate::array_items::opens_array;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Indents each line by the blocks it is in. With stick_comment the comment
/// before "} else" keeps the indent of the "}".
#[derive(Clone, Copy, Default)]
pub struct StatementIndentation {
    pub stick_comment: bool,
}

impl Fixer for StatementIndentation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\StatementIndentationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/StatementIndentationFixer.php")
    }

    fn priority(&self) -> i32 {
        -3
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        let key = "stick_comment_to_next_continuous_control_statement";
        if let Some(stick) = options.get(key).and_then(Value::as_bool) {
            f.stick_comment = stick;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if s.is_empty() {
            return false;
        }
        let mut walk = Walk::new(s);
        walk.stick_comment = self.stick_comment;
        let mut changed = false;
        for i in 0..s.len() {
            match walk.step(s, i) {
                Step::Next => {}
                Step::Indent => changed |= walk.indent_line(s, i),
                Step::End => break,
            }
        }
        changed
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ScopeKind {
    Block,
    Signature,
    Statement,
}

struct Scope {
    kind: ScopeKind,
    /// its last token, or the one before that when it ends before a token
    end: usize,
    ends_before: bool,
    initial_indent: Vec<u8>,
    new_indent: Vec<u8>,
    is_indented: bool,
}

/// What starts at a token that comes later than the keyword it belongs to.
#[derive(Clone, Copy)]
enum BlockStart {
    /// the body of "if (...) foo();"
    WithoutBraces,
    Case,
    /// the ":" after the control keyword at the index
    Alternative(usize),
}

enum Step {
    Next,
    Indent,
    End,
}

/// An open bracket, and whether an "as" is directly in it.
struct Bracket {
    open: usize,
    seen_as: bool,
}

struct Walk {
    scopes: Vec<Scope>,
    starts: Vec<Option<BlockStart>>,
    brackets: Vec<Bracket>,
    /// the last token but for whitespace
    end: usize,
    last_indent: Vec<u8>,
    /// of the last line that starts in a block, before and after
    previous_initial: Vec<u8>,
    previous_new: Vec<u8>,
    stick_comment: bool,
}

impl Walk {
    fn new(s: &Stream) -> Self {
        let last = s.len() - 1;
        let end = last.saturating_sub(usize::from(s.kind(last) == Kind::Whitespace));
        let mut walk = Walk {
            scopes: Vec::new(),
            starts: vec![None; s.len()],
            brackets: Vec::new(),
            end,
            last_indent: indent_of(&s.at(0).value).to_vec(),
            previous_initial: Vec::new(),
            previous_new: Vec::new(),
            stick_comment: false,
        };
        walk.push(ScopeKind::Block, end, false);
        walk
    }

    fn push(&mut self, kind: ScopeKind, end: usize, is_indented: bool) {
        self.scopes.push(Scope {
            kind,
            end,
            ends_before: false,
            initial_indent: self.last_indent.clone(),
            new_indent: Vec::new(),
            is_indented,
        });
    }

    fn push_statement(&mut self, end: usize, ends_before: bool) {
        self.scopes.push(Scope {
            kind: ScopeKind::Statement,
            end,
            ends_before,
            initial_indent: self.previous_initial.clone(),
            new_indent: self.previous_new.clone(),
            is_indented: ends_before,
        });
    }

    /// Leaves the scopes that end at i; false when none is left.
    fn pop_ended(&mut self, i: usize) -> bool {
        while self.scopes.last().is_some_and(|scope| i >= scope.end) {
            self.scopes.pop();
        }
        !self.scopes.is_empty()
    }

    fn track_bracket(&mut self, s: &Stream, i: usize) {
        if s.kind(i) == Kind::Punct {
            match s.at(i).value.as_slice() {
                b"(" | b"[" | b"{" => self.brackets.push(Bracket {
                    open: i,
                    seen_as: false,
                }),
                b")" | b"]" | b"}" => {
                    self.brackets.pop();
                }
                _ => {}
            }
        } else if s.is_keyword(Some(i), b"as")
            && let Some(bracket) = self.brackets.last_mut()
        {
            bracket.seen_as = true;
        }
    }

    fn step(&mut self, s: &Stream, i: usize) -> Step {
        if i > 0 {
            self.track_bracket(s, i - 1);
        }
        if let Some(BlockStart::WithoutBraces) = self.starts[i] {
            let end = statement_end(s, i, s.len() - 1) + 1;
            self.push(ScopeKind::Block, end, true);
        }
        let t = s.at(i);
        if let Some((end, ends_before)) = self.block_end(s, i) {
            let scope = &self.scopes[self.scopes.len() - 1];
            let initial_indent = match scope.kind {
                ScopeKind::Signature => scope.initial_indent.clone(),
                _ => self.last_indent.clone(),
            };
            self.scopes.push(Scope {
                kind: ScopeKind::Block,
                end: end.unwrap_or(self.end),
                ends_before,
                initial_indent,
                new_indent: Vec::new(),
                is_indented: true,
            });
            return match self.pop_ended(i) {
                true => Step::Next,
                false => Step::End,
            };
        }
        if is_long_array_paren(s, i) || opens_array(s, i) {
            self.push_statement(s.match_forward(i).unwrap_or(0), false);
            return Step::Next;
        }
        if t.kind == Kind::Keyword {
            let is_property = is_property_start(s, i);
            if is_property || starts_signature(s, i) {
                let end = self.signature_end(s, i);
                let is_indented = is_property
                    || s.is_any_keyword(Some(i), &[b"extends", b"implements", b"const", b"case"]);
                self.push(ScopeKind::Signature, end, is_indented);
                return Step::Next;
            }
            if s.is_keyword(Some(i), b"function") && !is_import_kind(s, i) {
                self.push(ScopeKind::Signature, function_signature_end(s, i), false);
                return Step::Next;
            }
        }
        if t.kind == Kind::Whitespace {
            // PHP gets to the line after "<?php" at its first token, and it does
            // not get there for a token that starts a block or a signature
            let is_skipped = is_open_tag_newline(s, i) && self.starts_scope(s, i + 1);
            return match t.has_newline() && !is_skipped {
                true => Step::Indent,
                false => Step::Next,
            };
        }
        // PHP looks for a line break in "<?php " then and does not end a scope here
        if i > 1 && s.kind(i - 2) == Kind::OpenTag && matches!(&s.at(i - 1).value[..], b" " | b"\t")
        {
            return Step::Next;
        }
        // in PHP the line break after "?>" is part of the close tag, not HTML
        let is_close_tag_newline = t.kind == Kind::InlineHtml
            && matches!(&t.value[..], b"\n" | b"\r\n")
            && i > 0
            && s.kind(i - 1) == Kind::CloseTag;
        // a line can also start in HTML
        if t.kind == Kind::InlineHtml && t.has_newline() && !is_close_tag_newline {
            self.last_indent = indent_of(&t.value).to_vec();
        }
        if !self.pop_ended(i) {
            return Step::End;
        }
        if t.is_comment()
            || is_close_tag_newline
            || matches!(t.kind, Kind::OpenTag | Kind::CloseTag | Kind::AttributeEnd)
            || s.is_any_punct(Some(i), &[b";", b",", b"}"])
        {
            return Step::Next;
        }
        let scope = &self.scopes[self.scopes.len() - 1];
        if scope.kind == ScopeKind::Block {
            let end = statement_end(s, i, scope.end);
            if end != i {
                self.push_statement(end, true);
            }
        }
        Step::Next
    }

    /// A block, an array or a signature starts at i.
    fn starts_scope(&self, s: &Stream, i: usize) -> bool {
        i < s.len()
            && (self.block_end(s, i).is_some()
                || is_long_array_paren(s, i)
                || opens_array(s, i)
                || (s.kind(i) == Kind::Keyword
                    && (is_property_start(s, i)
                        || starts_signature(s, i)
                        || s.is_keyword(Some(i), b"function"))))
    }

    /// The end of the block that starts at i, if one does, and whether the block
    /// ends before that token. The end is None when it is missing.
    fn block_end(&self, s: &Stream, i: usize) -> Option<(Option<usize>, bool)> {
        match self.starts[i] {
            Some(BlockStart::Case) => {
                let (end, ends_before) = case_end(s, i);
                return Some((Some(end), ends_before));
            }
            Some(BlockStart::Alternative(keyword)) => {
                return Some((alternative_end(s, keyword), false));
            }
            _ => {}
        }
        match s.kind(i) {
            Kind::AttributeStart => Some((s.attribute_end(i), false)),
            Kind::Keyword if s.is_keyword(Some(i), b"use") && s.in_class_like_body(i) => {
                Some((s.next_punct(i, &[b";"]), false))
            }
            Kind::Punct => {
                let opens_block = match s.at(i).value.as_slice() {
                    b"{" => !is_dynamic_member(s, i),
                    b"[" => self.is_destructuring(s, i),
                    b"(" => !is_long_array_paren(s, i),
                    _ => false,
                };
                opens_block.then(|| (s.match_forward(i), false))
            }
            _ => None,
        }
    }

    /// The "[" at i starts "[$a] = ..." or is what a foreach assigns to.
    fn is_destructuring(&self, s: &Stream, i: usize) -> bool {
        let Some(close) = s.match_forward(i) else {
            return false;
        };
        s.is_punct(s.next_non_whitespace(close), b"=")
            || self.brackets.last().is_some_and(|bracket| {
                bracket.seen_as
                    && s.is_punct(Some(bracket.open), b"(")
                    && s.is_keyword(s.prev_meaningful(bracket.open), b"foreach")
            })
    }

    /// The end of the signature that starts at i. Notes where its block starts.
    fn signature_end(&mut self, s: &Stream, i: usize) -> usize {
        const CONTROL: &[&[u8]] = &[
            b"if", b"else", b"elseif", b"for", b"foreach", b"while", b"do",
        ];
        let can_lack_braces = s.is_any_keyword(Some(i), CONTROL);
        let mut end = i;
        let mut last_space = None;
        let mut last_paren = None;
        let mut ternaries = 0;
        let mut j = i;
        while j + 1 < s.len() {
            j += 1;
            let at = Some(j);
            if s.is_punct(at, b"(") {
                j = s.match_forward(j).unwrap_or(j);
                last_paren = Some(j);
            } else if opens_array(s, j) {
                j = s.match_forward(j).unwrap_or(j);
            } else if s.is_any_punct(at, &[b"{", b";", b"=>"]) || s.is_keyword(at, b"implements") {
                return j;
            } else if s.is_punct(at, b"?") {
                ternaries += 1;
            } else if s.is_punct(at, b":") {
                if ternaries == 0 {
                    if s.is_any_keyword(Some(i), &[b"case", b"default"]) {
                        self.starts[j] = Some(BlockStart::Case);
                    } else if opens_alternative_block(s, j) {
                        self.starts[j] = Some(BlockStart::Alternative(i));
                    }
                    return j;
                }
                ternaries -= 1;
            } else if can_lack_braces {
                if s.kind(j) == Kind::Whitespace {
                    last_space = at;
                    continue;
                }
                if !s.at(j).is_comment() {
                    self.starts[last_space.unwrap_or(j)] = Some(BlockStart::WithoutBraces);
                    return last_paren.unwrap_or(i);
                }
            }
            end = j;
        }
        end
    }

    /// Indents the line that starts after the line break at i.
    fn indent_line(&mut self, s: &mut Stream, i: usize) -> bool {
        // PHP sees the token after the comment as the next one then
        let is_after_open_tag = is_open_tag_newline(s, i);
        let old = &s.at(i).value;
        let scope = &self.scopes[self.scopes.len() - 1];
        let new = if scope.kind == ScopeKind::Statement {
            replace_statement_indent(old, &scope.initial_indent, &scope.new_indent)
        } else {
            self.previous_initial = indent_of(old).to_vec();
            let mut indent = scope.initial_indent.clone();
            if scope.is_indented
                && has_line_before_end(s, i, scope)
                && !(self.stick_comment && comment_sticks_to_alternative(s, i))
            {
                indent.extend_from_slice(s.indent().as_bytes());
            }
            let new = replace_block_indent(old, &indent);
            self.previous_new = indent_of(&new).to_vec();
            new
        };
        self.last_indent = indent_of(&new).to_vec();
        let mut changed = new != *old;
        if changed {
            s.set_value(i, new);
        }
        if i + 1 < s.len() && s.at(i + 1).is_comment() && !is_after_open_tag {
            let old = &s.at(i + 1).value;
            let new = replace_comment_indent(old, &self.previous_initial, &self.previous_new);
            if let Some(new) = new.filter(|new| new != old) {
                s.set_value(i + 1, new);
                changed = true;
            }
        }
        changed
    }
}

/// In PHP the line break at i is part of the open tag before it.
fn is_open_tag_newline(s: &Stream, i: usize) -> bool {
    matches!(&s.at(i).value[..], b"\n" | b"\r\n") && i > 0 && s.kind(i - 1) == Kind::OpenTag
}

/// The line after the line break at i is a comment before "} else" or "} elseif".
fn comment_sticks_to_alternative(s: &Stream, i: usize) -> bool {
    let Some(comment) = s
        .next_non_whitespace(i)
        .filter(|&c| s.kind(c) == Kind::Comment)
    else {
        return false;
    };
    let close = s.next_meaningful(comment);
    s.is_punct(close, b"}")
        && !s.is_punct(s.prev_meaningful(comment), b"{")
        && s.is_any_keyword(
            close.and_then(|c| s.next_meaningful(c)),
            &[b"else", b"elseif"],
        )
}

/// The line after the line break at i has something of the scope, not only its end.
fn has_line_before_end(s: &Stream, i: usize, scope: &Scope) -> bool {
    let end = scope.end + usize::from(scope.ends_before);
    let is_before_end = |j: usize| j < end.min(s.len());
    // a rule that dropped a token can leave two spaces in a row
    s.next_non_whitespace(i).is_some_and(is_before_end)
        || (is_before_end(i + 1) && s.at(i + 1).has_newline())
}

/// The blanks after the last line break.
fn indent_of(v: &[u8]) -> &[u8] {
    let Some(br) = v.iter().rposition(|c| matches!(c, b'\n' | b'\r')) else {
        return b"";
    };
    let line = &v[br + 1..];
    &line[..blanks(line)]
}

fn blanks(v: &[u8]) -> usize {
    v.iter().take_while(|c| matches!(c, b' ' | b'\t')).count()
}

/// Replaces "(\R+)\h*$" with "$1" and the indent. The "$" also matches before a
/// line break at the end, so a blank line there is indented too.
fn replace_block_indent(v: &[u8], indent: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len() + indent.len());
    let mut i = 0;
    while i < v.len() {
        let breaks = v[i..]
            .iter()
            .take_while(|c| matches!(c, b'\n' | b'\r'))
            .count();
        out.extend_from_slice(&v[i..i + breaks.max(1)]);
        i += breaks.max(1);
        let rest = &v[i..][blanks(&v[i..])..];
        if breaks > 0 && (rest.is_empty() || rest == b"\n") {
            out.extend_from_slice(indent);
            i = v.len() - rest.len();
        }
    }
    out
}

/// Keeps what the line is indented by beyond the initial indent.
fn replace_statement_indent(v: &[u8], initial: &[u8], new: &[u8]) -> Vec<u8> {
    let start = v
        .iter()
        .rposition(|c| matches!(c, b'\n' | b'\r'))
        .map_or(0, |br| br + 1);
    match v[start..].strip_prefix(initial) {
        Some(rest) => [&v[..start], new, rest].concat(),
        None => v.to_vec(),
    }
}

/// Indents the other lines of a comment like its first one.
fn replace_comment_indent(v: &[u8], initial: &[u8], new: &[u8]) -> Option<Vec<u8>> {
    if initial == new || !v.contains(&b'\n') {
        return None;
    }
    let mut out = Vec::with_capacity(v.len());
    for (k, line) in v.split_inclusive(|&c| c == b'\n').enumerate() {
        let rest = line.strip_prefix(initial).filter(|rest| {
            let text = rest.get(blanks(rest));
            k > 0 && text.is_some_and(|c| !matches!(c, b'\n' | b'\r' | 0x0b | 0x0c))
        });
        if let Some(rest) = rest {
            out.extend_from_slice(new);
            out.extend_from_slice(rest);
        } else {
            out.extend_from_slice(line);
        }
    }
    Some(out)
}

/// "$a->{...}" or "Foo::{...}"
fn is_dynamic_member(s: &Stream, brace: usize) -> bool {
    s.is_any_punct(s.prev_meaningful(brace), &[b"->", b"?->", b"::"])
}

fn is_long_array_paren(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"(") && s.is_keyword(s.prev_meaningful(i), b"array")
}

fn starts_signature(s: &Stream, i: usize) -> bool {
    const SIGNATURES: &[&[u8]] = &[
        b"use",
        b"if",
        b"else",
        b"elseif",
        b"for",
        b"foreach",
        b"while",
        b"do",
        b"switch",
        b"case",
        b"default",
        b"try",
        b"class",
        b"interface",
        b"trait",
        b"extends",
        b"implements",
        b"const",
        b"match",
        b"enum",
    ];
    s.is_any_keyword(Some(i), SIGNATURES) && !is_name(s, i) && !is_import_kind(s, i)
}

/// The "function" or "const" at i is in "use const A" or "use A\{function b}".
fn is_import_kind(s: &Stream, i: usize) -> bool {
    let prev = s.prev_meaningful(i);
    let is_after_brace =
        s.is_punct(prev, b"{") && s.is_punct(prev.and_then(|open| s.prev_meaningful(open)), b"\\");
    s.is_any_keyword(Some(i), &[b"function", b"const"])
        && (is_after_brace
            || s.is_keyword(prev, b"use")
            || (s.is_punct(prev, b",") && s.is_any_punct(following_name_end(s, i), &[b",", b"}"])))
}

/// The token after the name that follows the keyword at i.
fn following_name_end(s: &Stream, i: usize) -> Option<usize> {
    let mut next = s.next_meaningful(i);
    while let Some(n) = next.filter(|&n| s.kind(n) == Kind::Ident || s.is_punct(next, b"\\")) {
        next = s.next_meaningful(n);
    }
    next
}

/// The keyword at i names something: "new Match", "foo(default: 1)", "Enum::A".
fn is_name(s: &Stream, i: usize) -> bool {
    let prev = s.prev_meaningful(i);
    let next = s.next_meaningful(i);
    s.is_any_keyword(prev, &[b"new", b"function", b"const", b"instanceof"])
        || s.is_any_punct(prev, &[b"::", b"->", b"?->", b"\\"])
        || (s.is_any_punct(prev, &[b"(", b","]) && s.is_punct(next, b":"))
        || s.is_punct(next, b"::")
}

/// The "{" or ";" after the function at i.
fn function_signature_end(s: &Stream, i: usize) -> usize {
    let mut j = i + 1;
    while j < s.len() && !s.is_any_punct(Some(j), &[b"{", b";"]) {
        if s.is_punct(Some(j), b"(") {
            j = s.match_forward(j).unwrap_or(j);
        }
        j += 1;
    }
    j
}

const PROPERTY_MODIFIERS: &[&[u8]] = &[
    b"var",
    b"public",
    b"protected",
    b"private",
    b"static",
    b"readonly",
];

/// The keyword at i is the last modifier of a property, not of a promoted one.
fn is_property_start(s: &Stream, i: usize) -> bool {
    const VISIBILITY: &[&[u8]] = &[b"var", b"public", b"protected", b"private"];
    let next = s.next_meaningful(i);
    if !s.is_any_keyword(Some(i), PROPERTY_MODIFIERS)
        || next.is_none()
        || s.is_any_keyword(next, PROPERTY_MODIFIERS)
        || s.is_any_keyword(next, &[b"const", b"function"])
    {
        return false;
    }
    let mut has_visibility = false;
    let mut first = i;
    let mut modifier = Some(i);
    while let Some(m) = modifier.filter(|_| s.is_any_keyword(modifier, PROPERTY_MODIFIERS)) {
        has_visibility |= s.is_any_keyword(modifier, VISIBILITY);
        first = m;
        modifier = s.prev_meaningful(m);
    }
    let mut before = before_attributes(s, first);
    while let Some(b) = before.filter(|_| s.is_keyword(before, b"final")) {
        before = before_attributes(s, b);
    }
    has_visibility && !s.is_any_punct(before, &[b"(", b","])
}

fn before_attributes(s: &Stream, i: usize) -> Option<usize> {
    let mut prev = s.prev_meaningful(i);
    while let Some(start) = prev.and_then(|p| s.attribute_start_of(p)) {
        prev = s.prev_meaningful(start);
    }
    prev
}

/// The last token of the statement that starts at i, in the scope that ends at limit.
fn statement_end(s: &Stream, i: usize, limit: usize) -> usize {
    let mut ifs = 0;
    let mut dos = 0;
    let mut j = i;
    while j <= limit && j < s.len() {
        let is_if = s.is_keyword(Some(j), b"if");
        if is_if && !s.is_keyword(s.prev_meaningful(j), b"else") {
            ifs += 1;
        } else if s.is_keyword(Some(j), b"do") {
            dos += 1;
        }
        if s.is_any_punct(Some(j), &[b"(", b"{"]) || opens_array(s, j) {
            let is_dynamic = s.is_punct(Some(j), b"{") && is_dynamic_member(s, j);
            j = s.match_forward(j).unwrap_or(j);
            if is_dynamic {
                j += 1;
                continue;
            }
        }
        if !s.is_any_punct(Some(j), &[b";", b",", b"}"]) && s.kind(j) != Kind::CloseTag {
            j += 1;
            continue;
        }
        let next = s.next_meaningful(j);
        if let Some(n) = next {
            if ifs > 0 && s.is_any_keyword(next, &[b"else", b"elseif"]) {
                if s.is_keyword(next, b"else") && !s.is_keyword(s.next_meaningful(n), b"if") {
                    ifs -= 1;
                }
                j = n + 1;
                continue;
            }
            if dos > 0 && s.is_keyword(next, b"while") {
                dos -= 1;
                j = n + 1;
                continue;
            }
        }
        if let Some(end) = s.prev_non_whitespace(j) {
            return end;
        }
        break;
    }
    s.prev_meaningful(limit).unwrap_or(0)
}

/// The end of the body after the ":" at i, and whether it ends before that token.
fn case_end(s: &Stream, i: usize) -> (usize, bool) {
    let mut j = i;
    while j < s.len() {
        let at = Some(j);
        if s.is_keyword(at, b"switch") {
            let body = s
                .next_meaningful(j)
                .filter(|&open| s.is_punct(Some(open), b"("))
                .and_then(|open| s.match_forward(open))
                .and_then(|close| s.next_meaningful(close));
            let end = if s.is_punct(body, b":") {
                alternative_end(s, j)
            } else {
                body.filter(|_| s.is_punct(body, b"{"))
                    .and_then(|open| s.match_forward(open))
            };
            j = end.unwrap_or(j);
        } else if s.is_punct(at, b"{") {
            j = s.match_forward(j).unwrap_or(j);
        } else if s.is_any_keyword(at, &[b"case", b"default"]) {
            return (j, false);
        } else if s.is_punct(at, b"}") || s.is_keyword(at, b"endswitch") {
            return (s.prev_non_whitespace(j).unwrap_or(0), true);
        }
        j += 1;
    }
    (s.len() - 1, true)
}

/// The keywords that end the alternative syntax block of the one at i.
fn alternative_ends(s: &Stream, i: usize) -> Option<&'static [&'static [u8]]> {
    if s.kind(i) != Kind::Keyword {
        return None;
    }
    Some(match s.at(i).value.to_ascii_lowercase().as_slice() {
        b"if" | b"elseif" => &[b"endif", b"else", b"elseif"],
        b"else" => &[b"endif"],
        b"for" => &[b"endfor"],
        b"foreach" => &[b"endforeach"],
        b"while" => &[b"endwhile"],
        b"switch" => &[b"endswitch"],
        _ => return None,
    })
}

/// AlternativeSyntaxAnalyzer::findAlternativeSyntaxBlockEnd
pub(super) fn alternative_end(s: &Stream, keyword: usize) -> Option<usize> {
    let ends = alternative_ends(s, keyword)?;
    let word = &s.at(keyword).value;
    let mut j = keyword + 1;
    while j < s.len() {
        if s.is_any_keyword(Some(j), ends) {
            return Some(j);
        }
        if s.is_keyword(Some(j), word) && starts_alternative(s, j) {
            j = alternative_end(s, j)?;
        }
        j += 1;
    }
    None
}

fn starts_alternative(s: &Stream, keyword: usize) -> bool {
    let mut next = s.next_meaningful(keyword);
    if let Some(open) = next.filter(|_| s.is_punct(next, b"(")) {
        next = s
            .match_forward(open)
            .map_or(next, |close| s.next_meaningful(close));
    }
    s.is_punct(next, b":")
}
