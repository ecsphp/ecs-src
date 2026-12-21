use super::no_multiple_statements_per_line::line_indent;
use crate::array_items::{set_space_after, set_space_before};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts the "{" of classes and named functions on the next line and any other
/// on the same line; a body starts and ends on a line of its own.
#[derive(Clone, Copy)]
pub struct BracesPosition {
    pub classes_next_line: bool,
    pub functions_next_line: bool,
    pub anonymous_classes_next_line: bool,
    pub anonymous_functions_next_line: bool,
    pub control_structures_next_line: bool,
    pub allow_single_line_anonymous_functions: bool,
    pub allow_single_line_empty_anonymous_classes: bool,
}

impl Default for BracesPosition {
    fn default() -> Self {
        BracesPosition {
            classes_next_line: true,
            functions_next_line: true,
            anonymous_classes_next_line: false,
            anonymous_functions_next_line: false,
            control_structures_next_line: false,
            allow_single_line_anonymous_functions: true,
            allow_single_line_empty_anonymous_classes: true,
        }
    }
}

impl Fixer for BracesPosition {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Basic\BracesPositionFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Basic/BracesPositionFixer.php")
    }

    fn priority(&self) -> i32 {
        -2
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        let position = |name: &str, next_line: &mut bool| {
            if let Some(v) = options.get(name).and_then(Value::as_str) {
                *next_line = v == "next_line_unless_newline_at_signature_end";
            }
        };
        position("classes_opening_brace", &mut f.classes_next_line);
        position("functions_opening_brace", &mut f.functions_next_line);
        position(
            "anonymous_classes_opening_brace",
            &mut f.anonymous_classes_next_line,
        );
        position(
            "anonymous_functions_opening_brace",
            &mut f.anonymous_functions_next_line,
        );
        position(
            "control_structures_opening_brace",
            &mut f.control_structures_next_line,
        );
        let flag = |name: &str, field: &mut bool| {
            if let Some(v) = options.get(name).and_then(Value::as_bool) {
                *field = v;
            }
        };
        flag(
            "allow_single_line_anonymous_functions",
            &mut f.allow_single_line_anonymous_functions,
        );
        flag(
            "allow_single_line_empty_anonymous_classes",
            &mut f.allow_single_line_empty_anonymous_classes,
        );
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // the end of the first body that stays on one line; those in it do too
        let mut single_line_until = None;
        let mut i = 0;
        while i < s.len() {
            if let Some(construct) = self.find_construct(s, i) {
                changed |= fix_construct(s, &construct, &mut single_line_until);
            }
            i += 1;
        }
        changed
    }
}

#[derive(Clone, Copy, PartialEq)]
enum SingleLine {
    Forbidden,
    Allowed,
    WhenEmpty,
}

struct Construct {
    /// its first token, or the end of the default value of a property
    index: usize,
    open: usize,
    on_next_line: bool,
    single_line: SingleLine,
}

impl Construct {
    fn new(index: usize, open: usize, on_next_line: bool, single_line: SingleLine) -> Self {
        Construct {
            index,
            open,
            on_next_line,
            single_line,
        }
    }
}

fn fix_construct(
    s: &mut Stream,
    construct: &Construct,
    single_line_until: &mut Option<usize>,
) -> bool {
    let mut changed = false;
    let mut open = construct.open;
    let close = s.match_forward(open);
    let len = s.len();
    let is_nested = single_line_until.is_some_and(|until| construct.index < until);
    let can_stay = construct.single_line != SingleLine::Forbidden || is_nested;
    let spans_lines = close.is_some_and(|close| {
        !can_stay
            || s.tokens()[open + 1..close].iter().any(|t| match t.kind {
                Kind::Whitespace => t.has_newline(),
                _ => construct.single_line == SingleLine::WhenEmpty && !t.is_comment(),
            })
    });
    let starts_single_line = close.is_some() && !spans_lines && single_line_until.is_none();

    if spans_lines && needs_line_break_after(s, open) {
        let line_break = [b"\n", line_indent(s, open)].concat();
        changed |= set_space_after(s, open, &line_break);
    }
    let on_next_line = construct.on_next_line && !ends_multiline_signature(s, open);
    let target = match on_next_line {
        true => target_after_comment(s, open),
        false => target_before_comments(s, open),
    };
    if let Some(target) = target {
        open = move_brace(s, open, target);
        changed = true;
    }
    if on_next_line || !follows_line_comment(s, open) {
        let want = match on_next_line {
            true => [b"\n", line_indent(s, construct.index)].concat(),
            false => b" ".to_vec(),
        };
        let len = s.len();
        changed |= set_space_before(s, open, &want);
        open += s.len() - len;
    }
    if spans_lines {
        changed |= break_before_close(s, open);
    }

    if starts_single_line {
        *single_line_until = s.match_forward(open);
    } else if let Some(until) = single_line_until.as_mut().filter(|_| is_nested) {
        *until = (*until + s.len()).saturating_sub(len);
    }
    changed
}

impl BracesPosition {
    /// What the token at i starts, one of the branches of BracesPositionFixer::applyFix.
    fn find_construct(&self, s: &Stream, i: usize) -> Option<Construct> {
        const CONTROL: &[&[u8]] = &[
            b"declare", b"do", b"else", b"elseif", b"finally", b"for", b"foreach", b"if", b"while",
            b"try", b"catch", b"switch", b"match",
        ];
        let at = Some(i);
        let anonymous_function = match self.allow_single_line_anonymous_functions {
            true => SingleLine::Allowed,
            false => SingleLine::Forbidden,
        };
        let control = self.control_structures_next_line;
        match s.kind(i) {
            Kind::Keyword if is_classy(s, i) => {
                let open =
                    (i + 1..s.len()).find(|&j| s.is_punct(Some(j), b"{") && opens_body(s, j))?;
                Some(match s.is_anonymous_class(i) {
                    true => Construct::new(
                        i,
                        open,
                        self.anonymous_classes_next_line,
                        match self.allow_single_line_empty_anonymous_classes {
                            true => SingleLine::WhenEmpty,
                            false => SingleLine::Forbidden,
                        },
                    ),
                    false => Construct::new(i, open, self.classes_next_line, SingleLine::Forbidden),
                })
            }
            Kind::Keyword if s.is_keyword(at, b"function") => {
                let open = (i + 1..s.len())
                    .find(|&j| s.is_any_punct(Some(j), &[b"{", b";"]) && !is_dynamic(s, j))
                    .filter(|&open| opens_body(s, open))?;
                Some(match is_lambda(s, i) {
                    true => Construct::new(
                        i,
                        open,
                        self.anonymous_functions_next_line,
                        anonymous_function,
                    ),
                    false => {
                        Construct::new(i, open, self.functions_next_line, SingleLine::Forbidden)
                    }
                })
            }
            Kind::Keyword if s.is_any_keyword(at, CONTROL) => {
                let open = s.next_meaningful(parenthesis_end(s, i))?;
                opens_body(s, open).then(|| Construct::new(i, open, control, SingleLine::Forbidden))
            }
            Kind::Variable if s.at(i).value != b"$" => hooked_property(s, i, control),
            Kind::Ident => {
                // a property hook: "get {" or "set(int $value) {"
                let p = s.prev_meaningful(i)?;
                let follows_member = s.is_any_punct(Some(p), &[b"}", b";"])
                    || s.kind(p) == Kind::AttributeEnd
                    || opens_hook_list(s, p);
                let open = follows_member
                    .then(|| s.next_meaningful(parenthesis_end(s, i)))
                    .flatten()?;
                opens_body(s, open).then(|| Construct::new(i, open, control, anonymous_function))
            }
            _ => None,
        }
    }
}

fn is_classy(s: &Stream, i: usize) -> bool {
    if s.is_keyword(Some(i), b"enum") {
        return s
            .next_meaningful(i)
            .is_some_and(|name| s.kind(name) == Kind::Ident);
    }
    s.is_class_like(i)
        && !s
            .next_meaningful(i)
            .is_some_and(|colon| s.is_named_argument_colon(colon))
}

fn is_lambda(s: &Stream, i: usize) -> bool {
    let mut next = s.next_meaningful(i);
    if s.is_punct(next, b"&") {
        next = next.and_then(|n| s.next_meaningful(n));
    }
    s.is_punct(next, b"(")
}

/// The variable at i is a property with a hook list that spans lines.
fn hooked_property(s: &Stream, i: usize, on_next_line: bool) -> Option<Construct> {
    let mut next = s.next_meaningful(i)?;
    let mut index = i;
    if s.is_punct(Some(next), b"=") {
        // an array as default value can have "{" in it
        next = s.next_meaningful(next)?;
        let array = match s.is_keyword(Some(next), b"array") {
            true => s.next_meaningful(next),
            false => s.is_punct(Some(next), b"[").then_some(next),
        };
        if let Some(array) = array {
            index = s.match_forward(array)?;
        }
    } else if !opens_hook_list(s, next) {
        return None;
    }
    let open = (index + 1..s.len())
        .find(|&j| {
            let t = s.at(j);
            s.is_any_punct(Some(j), &[b";", b"."])
                || t.kind == Kind::CloseTag
                || (t.kind == Kind::String && !t.is_literal())
                || (s.is_punct(Some(j), b"{") && !is_dynamic(s, j))
        })
        .filter(|&open| opens_hook_list(s, open))?;
    let close = s.match_forward(open)?;
    s.tokens()[open..=close]
        .iter()
        .any(|t| t.value.contains(&b'\n'))
        .then(|| Construct::new(index, open, on_next_line, SingleLine::Forbidden))
}

/// The ")" of the parentheses right after the token at i, or i without them.
fn parenthesis_end(s: &Stream, i: usize) -> usize {
    s.next_meaningful(i)
        .filter(|&open| s.is_punct(Some(open), b"("))
        .and_then(|open| s.match_forward(open))
        .unwrap_or(i)
}

/// The "{" at i is no plain brace for PHP-CS-Fixer: "$a->{$b}", "${$a}" or
/// "use A\{B, C}".
fn is_dynamic(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"{")
        && !s.opens_property_hooks(i, false)
        && s.prev_meaningful(i).is_some_and(|p| {
            s.at(p).is(Kind::Variable, b"$")
                || s.is_any_punct(Some(p), &[b"->", b"?->", b"::", b"\\"])
        })
}

fn opens_hook_list(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"{") && s.opens_property_hooks(i, false)
}

fn opens_body(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"{") && !s.opens_property_hooks(i, false) && !is_dynamic(s, i)
}

fn needs_line_break_after(s: &Stream, open: usize) -> bool {
    let after_comments = s.tokens()[open + 1..s.len() - 1]
        .iter()
        .find(|t| !t.is_comment());
    if after_comments.is_some_and(|t| t.kind == Kind::Whitespace && t.has_newline()) {
        return false;
    }
    let next = open + 1 + usize::from(s.is_inline_space(open + 1));
    !s.tokens().get(next).is_some_and(Token::is_comment)
        && !s
            .next_meaningful(open)
            .is_some_and(|next| s.kind(next) == Kind::CloseTag)
}

/// A comment before the brace would swallow it or split it from its line.
fn target_before_comments(s: &Stream, open: usize) -> Option<usize> {
    let previous = s.prev_meaningful(open)?;
    let mut target = None;
    let mut i = open - 1;
    while i > previous {
        if s.at(i).is_comment() {
            i -= 1;
            if s.kind(i) == Kind::Whitespace {
                target = Some(i);
            } else if i == previous {
                target = Some(previous + 1);
            }
        }
        i = i.saturating_sub(1);
    }
    target.filter(|&target| !s.at(target - 1).is_line_comment() && s.match_forward(open).is_some())
}

/// A comment after the brace stays on the line of the signature.
fn target_after_comment(s: &Stream, open: usize) -> Option<usize> {
    let before = s.at(open - 1);
    if before.kind == Kind::Whitespace && before.has_newline() {
        return None;
    }
    let close = s.match_forward(open)?;
    (open + 1..close)
        .take_while(|&i| match s.kind(i) {
            Kind::Whitespace => !s.at(i).has_newline(),
            _ => s.at(i).is_comment(),
        })
        .filter(|&i| s.at(i).is_line_comment() && s.kind(i + 1) == Kind::Whitespace)
        .last()
        .map(|i| i + 1)
}

fn follows_line_comment(s: &Stream, open: usize) -> bool {
    let before = open - 1;
    let before = before - usize::from(s.kind(before) == Kind::Whitespace);
    s.at(before).is_line_comment()
}

/// Moves the brace to target and returns where it is after the space left on
/// either side was merged.
fn move_brace(s: &mut Stream, open: usize, target: usize) -> usize {
    let first = target.min(open - 1);
    let last = target.max(open + 1);
    let mut tokens = s.tokens()[first..=last].to_vec();
    let (from, to) = (open - first, target - first);
    let is_space = |t: &Token| t.kind == Kind::Whitespace;
    if to > from {
        if is_space(&tokens[from + 1]) && is_space(&tokens[from - 1]) {
            tokens[from - 1].value.clear();
        }
        tokens[from..=to].rotate_left(1);
    } else {
        if is_space(&tokens[from - 1]) {
            if !tokens[from - 1].has_newline() {
                tokens[from - 1].value.clear();
            } else if is_space(&tokens[from + 1]) {
                let line = without_first_break(&tokens[from + 1].value).to_vec();
                tokens[from + 1].value = line.into();
            }
        }
        tokens[to..=from].rotate_right(1);
    }
    if is_space(&tokens[from]) && is_space(&tokens[from + 1]) {
        let space = std::mem::take(&mut tokens[from + 1].value);
        tokens[from].value.extend(space);
    }
    let dropped = tokens[..to].iter().filter(|t| t.value.is_empty()).count();
    tokens.retain(|t| !t.value.is_empty());
    s.replace_range(first, last, tokens);
    target - dropped
}

/// The space without its first line break and the blanks around that.
fn without_first_break(v: &[u8]) -> &[u8] {
    let skip_blanks = |v: &[u8]| v.iter().take_while(|c| matches!(c, b' ' | b'\t')).count();
    let v = &v[skip_blanks(v)..];
    let rest = v
        .strip_prefix(b"\r\n")
        .or(v.strip_prefix(b"\n"))
        .or(v.strip_prefix(b"\r"))
        .unwrap_or(v);
    &rest[skip_blanks(rest)..]
}

fn break_before_close(s: &mut Stream, open: usize) -> bool {
    let Some(close) = s.match_forward(open) else {
        return false;
    };
    let after_tag = s
        .prev_meaningful(close)
        .is_some_and(|p| s.kind(p) == Kind::OpenTag);
    if after_tag || (s.kind(close - 1) == Kind::Whitespace && s.at(close - 1).has_newline()) {
        return false;
    }
    let line_break = [b"\n", line_indent(s, open)].concat();
    set_space_before(s, close, &line_break)
}

/// The ")" of the signature is on a line of its own.
fn ends_multiline_signature(s: &Stream, open: usize) -> bool {
    let mut end = s.prev_meaningful(open);
    while let Some(p) = end.filter(|&p| is_return_type_part(s, p)) {
        end = s.prev_meaningful(p);
    }
    let Some(close) = end.filter(|&close| close > 0 && s.is_punct(end, b")")) else {
        return false;
    };
    let mut before = close - 1;
    if before > 0 && s.at(before).is_comment() {
        before -= 1;
    }
    s.kind(before) == Kind::Whitespace && s.at(before).has_newline()
}

fn is_return_type_part(s: &Stream, i: usize) -> bool {
    match s.kind(i) {
        Kind::Ident => true,
        Kind::Keyword => s.is_any_keyword(Some(i), &[b"static", b"array", b"callable"]),
        Kind::Punct => match s.at(i).value.as_slice() {
            b":" | b"?" | b"\\" | b"|" | b"&" => true,
            b"(" => s
                .match_forward(i)
                .is_some_and(|close| is_type_group(s, i, close)),
            b")" => s
                .match_backward(i)
                .is_some_and(|open| is_type_group(s, open, i)),
            _ => false,
        },
        _ => false,
    }
}

/// The parentheses of "(A&B)|null"
fn is_type_group(s: &Stream, open: usize, close: usize) -> bool {
    s.is_punct(s.prev_meaningful(open), b"|") || s.is_punct(s.next_meaningful(close), b"|")
}
