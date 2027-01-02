use super::native_function_casing::names_attribute;
use super::no_whitespace_before_comma_in_array::is_construct;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the trailing comma of a single-line list: "[1, 2, ]" -> "[1, 2]".
pub struct NoTrailingCommaInSingleline;

impl Fixer for NoTrailingCommaInSingleline {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Basic/NoTrailingCommaInSinglelineFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// "elements": the lists to fix, of "arguments", "array",
    /// "array_destructuring" and "group_import".
    fn with_config(&self, config: &Value) -> Option<Box<dyn Fixer>> {
        let Some(elements) = config.get("elements").and_then(Value::as_strings) else {
            return Some(Box::new(NoTrailingCommaInSingleline));
        };
        let known = ["arguments", "array", "array_destructuring", "group_import"];
        let elements = known.into_iter().filter(|k| elements.contains(k)).collect();
        Some(Box::new(NoTrailingCommaInSinglelineElements(elements)))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut close = s.len();
        while close > 0 {
            close -= 1;
            if !s.is_any_punct(Some(close), &[b")", b"]", b"}"])
                || !s.is_punct(s.prev_meaningful(close), b",")
            {
                continue;
            }
            let Some(open) = s.match_backward(close) else {
                continue;
            };
            if s.tokens()[open..=close].iter().any(|t| t.has_newline()) || !is_list(s, open) {
                continue;
            }
            let mut last = s.prev_meaningful(close);
            while let Some(comma) = last.filter(|_| s.is_punct(last, b",")) {
                s.remove_at(comma);
                last = s.prev_meaningful(comma);
            }
            while let Some(last) = last.filter(|&last| s.kind(last + 1) == Kind::Whitespace) {
                s.remove_at(last + 1);
            }
            // lists in this one can have trailing commas too
            close = close.min(s.len());
            changed = true;
        }
        changed
    }
}

/// The bracket opens an array, a group import or arguments, not those of a
/// closure or an attribute.
fn is_list(s: &Stream, open: usize) -> bool {
    let Some(prev) = s.prev_meaningful(open) else {
        return false;
    };
    match s.at(open).value.as_slice() {
        b"[" => !s.is_offset_open(open),
        b"{" => s.is_punct(Some(prev), b"\\"),
        _ => match s.kind(prev) {
            Kind::Variable => true,
            Kind::Ident => !is_attribute(s, prev),
            Kind::Punct => s.is_any_punct(Some(prev), &[b"]", b")"]),
            _ => s.is_any_keyword(
                Some(prev),
                &[b"array", b"list", b"class", b"static", b"isset", b"unset"],
            ),
        },
    }
}

/// The name that ends at i is the class of an attribute.
fn is_attribute(s: &Stream, i: usize) -> bool {
    let mut start = i;
    while let Some(separator) = s
        .prev_non_whitespace(start)
        .filter(|&p| s.is_punct(Some(p), b"\\"))
    {
        start = separator;
        let Some(name) = s
            .prev_non_whitespace(separator)
            .filter(|&p| s.kind(p) == Kind::Ident)
        else {
            break;
        };
        start = name;
    }
    s.prev_meaningful(start)
        .is_some_and(|p| s.kind(p) == Kind::AttributeStart)
        || names_attribute(s, start)
}

/// NoTrailingCommaInSingleline for some of its elements ("arguments", "array",
/// "array_destructuring", "group_import"), as a deprecated fixer configures it.
pub struct NoTrailingCommaInSinglelineElements(pub Vec<&'static str>);

impl Fixer for NoTrailingCommaInSinglelineElements {
    fn name(&self) -> &'static str {
        NoTrailingCommaInSingleline.name()
    }

    fn source_url(&self) -> String {
        NoTrailingCommaInSingleline.source_url()
    }

    fn priority(&self) -> i32 {
        NoTrailingCommaInSingleline.priority()
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut destructurings = None;
        let mut i = s.len();
        while i > 0 {
            i -= 1;
            if !s.is_any_punct(Some(i), &[b")", b"]", b"}"]) {
                continue;
            }
            let Some(comma) = s.prev_meaningful(i).filter(|&c| s.is_punct(Some(c), b",")) else {
                continue;
            };
            let Some(open) = s.match_backward(i) else {
                continue;
            };
            if s.tokens()[open..=i].iter().any(|t| t.has_newline())
                || !self.clears(s, open, &mut destructurings)
            {
                continue;
            }
            let mut last = Some(comma);
            while let Some(c) = last.filter(|&c| s.is_punct(Some(c), b",")) {
                s.remove_at(c);
                i -= 1;
                last = s.prev_meaningful(c);
            }
            while let Some(c) =
                last.filter(|&c| c + 1 < s.len() && s.kind(c + 1) == Kind::Whitespace)
            {
                s.remove_at(c + 1);
                i -= 1;
            }
            changed = true;
        }
        changed
    }
}

impl NoTrailingCommaInSinglelineElements {
    fn clears(&self, s: &Stream, open: usize, destructurings: &mut Option<Destructurings>) -> bool {
        let has = |element: &str| self.0.contains(&element);
        let prev = s.prev_meaningful(open);
        match category(s, open, destructurings) {
            "arrays" => has("array"),
            "array_destructuring" => has("array_destructuring"),
            "group_import" => has("group_import"),
            "arguments" | "parameters" => {
                if s.at(open).value != b"(" {
                    return false;
                }
                // the arguments of an attribute and the parameters of a closure stay
                let is_attribute =
                    prev.is_some_and(|p| s.kind(p) == Kind::Ident && is_attribute_name(s, p));
                !is_attribute && !s.is_any_keyword(prev, &[b"function", b"fn"]) && has("arguments")
            }
            // a call on a closing paren: "$f()(1,)"
            _ => s.at(open).value == b"(" && s.is_punct(prev, b")") && has("arguments"),
        }
    }
}

/// What the bracket at open opens, as TrailingCommaInMultilineFixer tells them apart.
/// The destructurings are found at the first "[", callers walk the file backwards.
pub(super) fn category(
    s: &Stream,
    open: usize,
    destructurings: &mut Option<Destructurings>,
) -> &'static str {
    if s.at(open).value == b"[" {
        return if s.is_offset_open(open) {
            ""
        } else if destructurings
            .get_or_insert_with(|| Destructurings::new(s))
            .contains(open)
        {
            "array_destructuring"
        } else {
            "arrays"
        };
    }
    let Some(p) = s.prev_meaningful(open) else {
        return "";
    };
    let prev = s.at(p);
    let is_word = |word: &[u8]| prev.value.eq_ignore_ascii_case(word);
    // "$a->list()" is a call
    let is_member = s.is_any_punct(s.prev_meaningful(p), &[b"->", b"?->", b"::"]);
    match s.at(open).value.as_slice() {
        b"{" if s.is_punct(Some(p), b"\\") => "group_import",
        b"{" => {
            let q = s
                .match_backward(p)
                .filter(|_| s.is_punct(Some(p), b")"))
                .and_then(|o| s.prev_meaningful(o));
            let is_match = q.is_some_and(|q| {
                s.at(q).value.eq_ignore_ascii_case(b"match") && !is_member_named_match(s, q)
            });
            if is_match { "match" } else { "" }
        }
        b"(" => match prev.kind {
            Kind::Keyword | Kind::Ident if is_word(b"array") && !is_member => "arrays",
            Kind::Keyword if is_word(b"list") => "array_destructuring",
            Kind::Keyword if is_word(b"function") || is_word(b"fn") => "parameters",
            Kind::Ident
                if [&b"exit"[..], b"die", b"eval"].iter().any(|w| is_word(w))
                    && is_construct(s, p) =>
            {
                ""
            }
            Kind::Ident => {
                let pp = s.prev_meaningful(p);
                if pp.is_some_and(|pp| s.at(pp).value.eq_ignore_ascii_case(b"function")) {
                    "parameters"
                } else {
                    "arguments"
                }
            }
            Kind::Variable => "arguments",
            Kind::Keyword
                if [&b"class"[..], b"static", b"isset", b"unset"]
                    .iter()
                    .any(|w| is_word(w)) =>
            {
                "arguments"
            }
            Kind::Punct if prev.value == b"]" => "arguments",
            _ => "",
        },
        _ => "",
    }
}

/// The "match" at i names a method or is called as one.
fn is_member_named_match(s: &Stream, i: usize) -> bool {
    let mut p = s.prev_meaningful(i);
    if s.is_punct(p, b"&") {
        p = p.and_then(|p| s.prev_meaningful(p));
    }
    let Some(p) = p else {
        return false;
    };
    let prev = s.at(p);
    if prev.kind == Kind::Punct {
        return matches!(prev.value.as_slice(), b"->" | b"?->" | b"::");
    }
    prev.value.eq_ignore_ascii_case(b"function")
}

/// Every "[" of a file that is a target of a destructuring, found in one walk: a
/// scan back to the enclosing bracket for each "[" of a large array is quadratic.
/// The answers stay right while only tokens after the asked "[" change.
pub(super) struct Destructurings(Vec<bool>);

impl Destructurings {
    pub(super) fn new(s: &Stream) -> Self {
        struct Bracket {
            open: usize,
            seen_as: bool,
        }
        let mut destructurings = vec![false; s.len()];
        // each "[" with the bracket it is in, in order
        let mut squares: Vec<(usize, Option<usize>)> = Vec::new();
        let mut brackets: Vec<Bracket> = Vec::new();
        // match_forward() counts only "[" and "]", so they have their own stack
        let mut open_squares: Vec<usize> = Vec::new();
        let mut prev = None;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.is_trivia() {
                continue;
            }
            if t.kind == Kind::Punct {
                match t.value.as_slice() {
                    b")" | b"}" => {
                        brackets.pop();
                    }
                    b"]" => {
                        brackets.pop();
                        if let Some(open) = open_squares.pop()
                            && s.is_punct(s.next_meaningful(i), b"=")
                        {
                            destructurings[open] = true;
                        }
                    }
                    b"(" | b"{" => brackets.push(Bracket {
                        open: i,
                        seen_as: false,
                    }),
                    b"[" => {
                        let around = brackets.last();
                        let in_foreach_head = || {
                            around.is_some_and(|b| {
                                b.seen_as
                                    && s.is_punct(Some(b.open), b"(")
                                    && s.prev_meaningful(b.open).is_some_and(|p| {
                                        s.at(p).value.eq_ignore_ascii_case(b"foreach")
                                    })
                            })
                        };
                        destructurings[i] = prev.is_some_and(|p| is_as(s, p))
                            || (s.is_punct(prev, b"=>") && in_foreach_head());
                        squares.push((i, around.map(|b| b.open)));
                        open_squares.push(i);
                        brackets.push(Bracket {
                            open: i,
                            seen_as: false,
                        });
                    }
                    _ => {}
                }
            } else if is_as(s, i)
                && let Some(bracket) = brackets.last_mut()
            {
                bracket.seen_as = true;
            }
            prev = Some(i);
        }
        // the enclosing "[" comes first, so its answer is final here
        for (open, enclosing) in squares {
            let Some(enclosing) = enclosing.filter(|_| !destructurings[open]) else {
                continue;
            };
            destructurings[open] = match s.at(enclosing).value.as_slice() {
                b"[" => destructurings[enclosing] && !s.is_offset_open(enclosing),
                b"(" => s.is_keyword(s.prev_meaningful(enclosing), b"list"),
                _ => false,
            };
        }
        Destructurings(destructurings)
    }

    pub(super) fn contains(&self, open: usize) -> bool {
        self.0[open]
    }
}

fn is_as(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    matches!(t.kind, Kind::Keyword | Kind::Ident) && t.value.eq_ignore_ascii_case(b"as")
}

/// The name that ends at end is the class of an attribute: right after "#["
/// or a "," at its top level.
fn is_attribute_name(s: &Stream, end: usize) -> bool {
    let Some(q) = s.prev_meaningful(qualified_name_start(s, end)) else {
        return false;
    };
    if s.kind(q) == Kind::AttributeStart {
        return true;
    }
    if !s.is_punct(Some(q), b",") {
        return false;
    }
    let mut depth = 0;
    for j in (0..q).rev() {
        match s.kind(j) {
            Kind::AttributeStart => return depth == 0,
            Kind::AttributeEnd => return false,
            Kind::Punct => match s.at(j).value.as_slice() {
                b")" | b"]" | b"}" => depth += 1,
                b"(" | b"[" | b"{" if depth == 0 => return false,
                b"(" | b"[" | b"{" => depth -= 1,
                b";" => return false,
                _ => {}
            },
            _ => {}
        }
    }
    false
}

fn qualified_name_start(s: &Stream, end: usize) -> usize {
    let mut start = end;
    loop {
        let Some(p) = s
            .prev_non_whitespace(start)
            .filter(|&p| s.is_punct(Some(p), b"\\"))
        else {
            return start;
        };
        match s
            .prev_non_whitespace(p)
            .filter(|&pp| s.kind(pp) == Kind::Ident)
        {
            Some(pp) => start = pp,
            // a leading "\Foo"
            None => return p,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Destructurings, is_as};
    use crate::stream::Stream;
    use crate::token::Kind;

    /// The "[" at open is a target of a destructuring assignment.
    fn is_destructuring(s: &Stream, open: usize) -> bool {
        if s.is_punct(
            s.match_forward(open)
                .and_then(|close| s.next_meaningful(close)),
            b"=",
        ) {
            return true;
        }
        let prev = s.prev_meaningful(open);
        if prev.is_some_and(|p| is_as(s, p))
            || (s.is_punct(prev, b"=>") && in_foreach_head(s, open))
        {
            return true;
        }
        let Some(enclosing) = enclosing(s, open) else {
            return false;
        };
        match s.at(enclosing).value.as_slice() {
            b"[" => !s.is_offset_open(enclosing) && is_destructuring(s, enclosing),
            b"(" => s.is_keyword(s.prev_meaningful(enclosing), b"list"),
            _ => false,
        }
    }

    /// The bracket that the token at i is in.
    fn enclosing(s: &Stream, i: usize) -> Option<usize> {
        let mut depth = 0;
        for j in (0..i).rev() {
            if s.kind(j) != Kind::Punct {
                continue;
            }
            match s.at(j).value.as_slice() {
                b")" | b"]" | b"}" => depth += 1,
                b"(" | b"[" | b"{" if depth == 0 => return Some(j),
                b"(" | b"[" | b"{" => depth -= 1,
                _ => {}
            }
        }
        None
    }

    /// The token at i comes after the "as" in the head of a foreach.
    fn in_foreach_head(s: &Stream, i: usize) -> bool {
        let mut depth = 0;
        let mut seen_as = false;
        for j in (0..i).rev() {
            if s.kind(j) == Kind::Punct {
                match s.at(j).value.as_slice() {
                    b")" | b"]" | b"}" => depth += 1,
                    b"(" | b"[" | b"{" if depth > 0 => depth -= 1,
                    b"(" if seen_as => {
                        return s
                            .prev_meaningful(j)
                            .is_some_and(|p| s.at(p).value.eq_ignore_ascii_case(b"foreach"));
                    }
                    b"(" | b"[" | b"{" => return false,
                    _ => {}
                }
                continue;
            }
            if depth == 0 && is_as(s, j) {
                seen_as = true;
            }
        }
        false
    }

    /// Destructurings has the answers of is_destructuring(), in broken code too
    #[test]
    fn destructurings_match_the_backward_scans() {
        const PARTS: [&str; 20] = [
            "[", "[", "[", "]", "]", "]", "(", ")", "{", "}", "=", "=>", ",", " as ", "foreach",
            "list", "$a", "foo", "/* c */", " ",
        ];
        let mut state: u32 = 1;
        let mut destructurings = 0;
        for _ in 0..20_000 {
            let mut code = String::from("<?php ");
            for _ in 0..30 {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                code.push_str(PARTS[state as usize % PARTS.len()]);
            }
            let s = Stream::from_source(code.as_bytes());
            let found = Destructurings::new(&s);
            for i in (0..s.len()).filter(|&i| s.is_punct(Some(i), b"[")) {
                let expected = is_destructuring(&s, i);
                assert_eq!(found.contains(i), expected, "[ at token {i} of {code}");
                destructurings += usize::from(expected);
            }
        }
        assert!(destructurings > 1_000);
    }
}
