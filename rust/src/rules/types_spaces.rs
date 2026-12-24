use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes single-line whitespace around "|" and "&" of a type and of a catch,
/// or with space "single" puts one space on each side.
#[derive(Clone, Copy, Default)]
pub struct TypesSpaces {
    pub single: bool,
    pub catch_single: bool,
}

impl Fixer for TypesSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/TypesSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        -1
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        let is_single = |key: &str| {
            options
                .get(key)
                .and_then(Value::as_str)
                .map(|v| v == "single")
        };
        if let Some(single) = is_single("space") {
            f.single = single;
        }
        f.catch_single = is_single("space_multiple_catch").unwrap_or(f.single);
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut catch_end: Option<usize> = None;
        let mut i = 0;
        while i < s.len() {
            if s.is_keyword(Some(i), b"catch") {
                catch_end = s
                    .next_non_whitespace(i)
                    .filter(|&open| s.is_punct(Some(open), b"("))
                    .and_then(|open| (open..s.len()).find(|&j| s.is_punct(Some(j), b")")));
            }
            let in_catch = catch_end.is_some_and(|end| i < end);
            let is_type_operator = if in_catch {
                s.is_punct(Some(i), b"|")
            } else {
                (s.is_punct(Some(i), b"|") || s.is_punct(Some(i), b"&")) && joins_types(s, i)
            };
            if is_type_operator {
                let single = if in_catch {
                    self.catch_single
                } else {
                    self.single
                };
                let len = s.len();
                let (at, spaced) = space_operator(s, i, single);
                catch_end = catch_end.map(|end| (end + s.len()).saturating_sub(len));
                i = at;
                changed |= spaced;
            }
            i += 1;
        }
        changed
    }
}

/// Spaces the operator at i and returns its new index.
fn space_operator(s: &mut Stream, mut i: usize, single: bool) -> (usize, bool) {
    let mut changed = false;
    if s.is_inline_space(i + 1) {
        if !single {
            s.remove_at(i + 1);
            changed = true;
        } else if s.at(i + 1).value != b" " {
            s.set_value(i + 1, b" ");
            changed = true;
        }
    } else if single && i + 1 < s.len() && s.kind(i + 1) != Kind::Whitespace {
        s.insert_at(i + 1, Token::new(Kind::Whitespace, b" "));
        changed = true;
    }
    if i == 0 {
        return (i, changed);
    }
    if s.is_inline_space(i - 1) {
        if !single {
            s.remove_at(i - 1);
            i -= 1;
            changed = true;
        } else if s.at(i - 1).value != b" " {
            s.set_value(i - 1, b" ");
            changed = true;
        }
    } else if single && s.kind(i - 1) != Kind::Whitespace {
        s.insert_at(i, Token::new(Kind::Whitespace, b" "));
        i += 1;
        changed = true;
    }
    (i, changed)
}

/// The "|" or "&" at i stands in a return, parameter or property type, and is
/// not a bitwise operator.
fn joins_types(s: &Stream, i: usize) -> bool {
    let next = s.next_non_whitespace(i);
    if !s.prev_non_whitespace(i).is_some_and(|p| s.is_type_name(p))
        || !(next.is_some_and(|n| s.is_type_name(n))
            || s.is_punct(next, b"?")
            || s.is_punct(next, b"\\"))
    {
        return false;
    }
    if in_return_type(s, i) {
        return true;
    }
    let mut end = next;
    while let Some(n) = end.filter(|&n| s.is_type_part(n)) {
        end = s.next_non_whitespace(n);
    }
    if !end.is_some_and(|n| s.kind(n) == Kind::Variable) {
        return false;
    }
    let Some(start) = s.before_type(i) else {
        return false;
    };
    s.is_property_modifier(start)
        || ((s.is_punct(Some(start), b"(") || s.is_punct(Some(start), b","))
            && s.enclosing_parameter_list(i).is_some())
}

fn in_return_type(s: &Stream, i: usize) -> bool {
    let mut prev = s.prev_non_whitespace(i);
    while let Some(p) = prev {
        if s.is_punct(prev, b":") {
            return s.is_return_type_colon(p);
        }
        let t = s.at(p);
        let is_part = t.kind == Kind::Ident
            || (t.kind == Kind::Punct && matches!(t.value.as_slice(), b"?" | b"|" | b"&" | b"\\"));
        if !is_part {
            return false;
        }
        prev = s.prev_non_whitespace(p);
    }
    false
}
