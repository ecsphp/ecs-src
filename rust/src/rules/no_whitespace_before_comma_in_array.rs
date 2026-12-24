use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes single-line whitespace before a comma of an array: "[1 , 2]" -> "[1, 2]".
#[derive(Clone, Copy, Default)]
pub struct NoWhitespaceBeforeCommaInArray {
    /// Also after the end of a heredoc.
    pub after_heredoc: bool,
}

impl Fixer for NoWhitespaceBeforeCommaInArray {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\NoWhitespaceBeforeCommaInArrayFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/NoWhitespaceBeforeCommaInArrayFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("after_heredoc").and_then(Value::as_bool) {
            f.after_heredoc = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let kinds = square_kinds(s);
        let mut scopes: Vec<Scope> = Vec::new();
        let mut spaces = Vec::new();
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind != Kind::Punct {
                continue;
            }
            let top = scopes.last().copied().unwrap_or(Scope::Other);
            match t.value.as_slice() {
                b"[" if kinds[i] == Square::Array || top != Scope::Other => {
                    scopes.push(Scope::Array)
                }
                b"[" => scopes.push(Scope::Other),
                b"(" => {
                    let prev = s.prev_meaningful(i);
                    scopes.push(if s.is_keyword(prev, b"array") {
                        Scope::LongArray
                    } else if prev.is_some_and(|p| kinds[p] == Square::Array) {
                        Scope::Array
                    } else {
                        Scope::Other
                    });
                }
                b"{" if top != Scope::Other && is_dynamic_brace(s, i) => scopes.push(Scope::Array),
                b"{" => scopes.push(Scope::Other),
                b")" | b"]" | b"}" => {
                    scopes.pop();
                }
                b"," if top == Scope::Array && i > 0 && s.is_inline_space(i - 1) => {
                    // PHP before 7.3 needs the line break after a heredoc
                    if self.after_heredoc || i < 2 || !s.at(i - 2).ends_heredoc() {
                        spaces.push(i - 1);
                    }
                }
                _ => {}
            }
        }
        for &i in spaces.iter().rev() {
            s.remove_at(i);
        }
        !spaces.is_empty()
    }
}

/// What an open bracket means for the commas in it. Like blink, the commas of a
/// long "array(...)" itself are left alone.
#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Array,
    LongArray,
    Other,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Square {
    Index,
    Destructuring,
    Array,
}

/// SquareBraceTransformer: the kind of each "[", by index.
pub(super) fn square_kinds(s: &Stream) -> Vec<Square> {
    let mut kinds = vec![Square::Index; s.len()];
    for i in 0..s.len() {
        if !s.is_punct(Some(i), b"[") || kinds[i] != Square::Index {
            continue;
        }
        if !is_destructuring(s, i) {
            let prev = s.prev_meaningful(i);
            if !s.is_punct(prev, b"}") && !prev.is_some_and(|p| ends_indexable(s, p)) {
                kinds[i] = Square::Array;
            }
            continue;
        }
        kinds[i] = Square::Destructuring;
        let end = s.match_forward(i).unwrap_or(0);
        let mut prev = i;
        while let Some(j) = s.next_meaningful(prev).filter(|&j| j < end) {
            if s.is_punct(Some(j), b"[")
                && kinds[j] == Square::Index
                && (kinds[prev] == Square::Destructuring || s.is_punct(Some(prev), b","))
            {
                kinds[j] = Square::Destructuring;
            }
            prev = j;
        }
    }
    kinds
}

fn is_destructuring(s: &Stream, i: usize) -> bool {
    if let Some(p) = s.prev_meaningful(i) {
        let closes_dynamic_brace = s.is_punct(Some(p), b"}")
            && s.match_backward(p)
                .is_some_and(|open| is_dynamic_brace(s, open));
        if closes_dynamic_brace || ends_indexable(s, p) {
            return false;
        }
        if s.is_keyword(Some(p), b"as") {
            return true;
        }
        if s.is_punct(Some(p), b"=>") {
            let Some(key) = s
                .prev_meaningful(p)
                .filter(|&k| s.kind(k) == Kind::Variable)
            else {
                return false;
            };
            if s.is_keyword(s.prev_meaningful(key), b"as") {
                return true;
            }
        }
    }
    let after = s.match_forward(i).and_then(|end| s.next_meaningful(end));
    s.is_punct(after, b"=")
}

/// The "{" of "$a->{...}" or "${...}".
pub(super) fn is_dynamic_brace(s: &Stream, open: usize) -> bool {
    let before = open.checked_sub(1);
    s.is_punct(before, b"->")
        || s.is_punct(before, b"?->")
        || s.prev_meaningful(open)
            .is_some_and(|p| s.at(p).is(Kind::Variable, b"$"))
}

/// The token at p ends a value that a "[" after it indexes.
fn ends_indexable(s: &Stream, p: usize) -> bool {
    let t = s.at(p);
    match t.kind {
        Kind::Variable => true,
        Kind::Ident => !is_construct(s, p),
        Kind::String => t.closes_string() && !t.is_shell_exec() && !t.ends_heredoc(),
        Kind::Punct if t.value == b")" => s
            .match_backward(p)
            .is_none_or(|open| !s.is_cast_paren(open) && !opens_instantiation(s, open)),
        Kind::Punct => t.value == b"]",
        _ => false,
    }
}

/// The "(" of "(new Foo)", a custom token in PHP-CS-Fixer.
pub(super) fn opens_instantiation(s: &Stream, open: usize) -> bool {
    if !s.is_keyword(s.next_meaningful(open), b"new") {
        return false;
    }
    let Some(p) = s.prev_meaningful(open) else {
        return true;
    };
    let t = s.at(p);
    match t.kind {
        Kind::Punct => !matches!(t.value.as_slice(), b")" | b"]"),
        Kind::Variable => false,
        Kind::Ident => is_construct(s, p),
        Kind::Keyword => !matches!(
            t.value.to_ascii_lowercase().as_slice(),
            b"array"
                | b"class"
                | b"elseif"
                | b"for"
                | b"foreach"
                | b"if"
                | b"static"
                | b"switch"
                | b"while"
        ),
        _ => true,
    }
}

/// The name at i is exit, die, eval or a magic constant, which have their own
/// token in PHP unless they name a member or declaration.
pub(super) fn is_construct(s: &Stream, i: usize) -> bool {
    let is_word = matches!(
        s.at(i).value.to_ascii_lowercase().as_slice(),
        b"exit"
            | b"die"
            | b"eval"
            | b"__halt_compiler"
            | b"__class__"
            | b"__dir__"
            | b"__file__"
            | b"__function__"
            | b"__line__"
            | b"__method__"
            | b"__namespace__"
            | b"__trait__"
            | b"__property__"
    );
    if !is_word || (i + 1 < s.len() && s.is_punct(Some(i + 1), b"\\")) {
        return false;
    }
    let Some(p) = s.prev_meaningful(i) else {
        return true;
    };
    let next = s.next_meaningful(i);
    let is_name = s.is_punct(next, b"=")
        || next.is_some_and(|n| s.is_named_argument_colon(n))
        || (s.kind(p) == Kind::Punct
            && matches!(s.at(p).value.as_slice(), b"->" | b"?->" | b"::" | b"\\"))
        || (s.is_keyword(Some(p), b"case") && s.is_punct(next, b";"))
        || s.is_keyword(Some(p), b"function")
        || s.is_keyword(Some(p), b"const");
    !is_name
}
