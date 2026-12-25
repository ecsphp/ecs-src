use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Adds the missing parentheses of an instantiation: "new Foo" -> "new Foo()".
/// With named_class or anonymous_class off, it removes the empty parentheses of
/// those instead.
#[derive(Clone, Copy, Default)]
pub struct NewWithParentheses {
    pub skip_named_class: bool,
    pub skip_anonymous_class: bool,
}

impl Fixer for NewWithParentheses {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/NewWithParenthesesFixer.php")
    }

    fn priority(&self) -> i32 {
        38
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(named) = options.get("named_class").and_then(Value::as_bool) {
            f.skip_named_class = !named;
        }
        if let Some(anonymous) = options.get("anonymous_class").and_then(Value::as_bool) {
            f.skip_anonymous_class = !anonymous;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if !s.is_keyword(Some(i), b"new") {
                continue;
            }
            let class = after_attributes(s, s.next_non_whitespace(i));
            let anonymous = s.is_keyword(class, b"class");
            if anonymous && self.skip_anonymous_class {
                changed |= class.is_some_and(|class| remove_empty_parentheses(s, class));
                continue;
            }
            if !anonymous && self.skip_named_class {
                changed |= class
                    .and_then(|class| class_end(s, class))
                    .is_some_and(|end| remove_empty_named_parentheses(s, end - 1));
                continue;
            }
            if s.is_keyword(Some(i), b"new")
                && let Some(end) = class.and_then(|class| class_end(s, class))
                && !s.is_punct(s.next_non_whitespace(end - 1), b"(")
            {
                s.insert_slice_at(
                    end,
                    vec![Token::new(Kind::Punct, b"("), Token::new(Kind::Punct, b")")],
                );
                changed = true;
            }
        }
        changed
    }
}

/// The token after the attributes of "new #[A] class", from i. None when an
/// attribute has arguments: PHP-CS-Fixer stops at their "(" and leaves it.
fn after_attributes(s: &Stream, mut i: Option<usize>) -> Option<usize> {
    while let Some(start) = i.filter(|&k| s.kind(k) == Kind::AttributeStart) {
        let end = s.attribute_end(start)?;
        if s.next_punct(start, &[b"(", b","]).is_some_and(|k| k < end) {
            return None;
        }
        i = s.next_non_whitespace(end);
    }
    i
}

/// Index after the class reference at i; None for "new (expr)".
fn class_end(s: &Stream, i: usize) -> Option<usize> {
    if s.is_keyword(Some(i), b"class") {
        return Some(i + 1);
    }
    if s.kind(i) == Kind::Variable {
        return Some(member_chain_end(s, i + 1, &[b"->", b"?->", b"::"]));
    }
    let name_len = (i..s.len()).take_while(|&k| is_name_part(s, k)).count();
    (name_len > 0).then(|| member_chain_end(s, i + name_len, &[b"::"]))
}

fn is_name_part(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Ident
        || s.is_punct(Some(i), b"\\")
        || [&b"self"[..], b"parent", b"static"]
            .iter()
            .any(|word| s.is_keyword(Some(i), word))
}

/// Index after the members and "[...]" that start at k: "->prop", "::$name".
fn member_chain_end(s: &Stream, mut k: usize, operators: &[&[u8]]) -> usize {
    while k < s.len() {
        let end = if s.is_punct(Some(k), b"[") {
            s.match_forward(k)
        } else if operators.iter().any(|op| s.is_punct(Some(k), op)) {
            s.next_non_whitespace(k)
                .filter(|&m| matches!(s.kind(m), Kind::Ident | Kind::Variable))
        } else {
            None
        };
        let Some(end) = end else {
            break;
        };
        k = end + 1;
    }
    k
}

/// Removes the "()" after the class reference that ends at class_end, unless a
/// method is called on the instance. The whitespace around it stays.
fn remove_empty_named_parentheses(s: &mut Stream, class_end: usize) -> bool {
    let Some(open) = s
        .next_meaningful(class_end)
        .filter(|&o| s.is_punct(Some(o), b"("))
    else {
        return false;
    };
    let Some(close) = s
        .next_meaningful(open)
        .filter(|&c| s.is_punct(Some(c), b")"))
    else {
        return false;
    };
    if s.is_any_punct(s.next_meaningful(close), &[b"->", b"?->"]) {
        return false;
    }
    for i in [close, open] {
        s.remove_at(i);
        if i > 0
            && i < s.len()
            && s.kind(i) == Kind::Whitespace
            && s.kind(i - 1) == Kind::Whitespace
        {
            let mut merged = s.at(i - 1).value.clone();
            merged.extend_from_slice(&s.at(i).value);
            s.set_value(i - 1, merged);
            s.remove_at(i);
        }
    }
    true
}

/// Removes the "()" after the "class" of an anonymous class, unless a method is
/// called on the instance.
fn remove_empty_parentheses(s: &mut Stream, class: usize) -> bool {
    let Some(open) = s
        .next_non_whitespace(class)
        .filter(|&o| s.is_punct(Some(o), b"("))
    else {
        return false;
    };
    let Some(close) = s
        .next_non_whitespace(open)
        .filter(|&c| s.is_punct(Some(c), b")"))
    else {
        return false;
    };
    if s.is_any_punct(s.next_non_whitespace(close), &[b"->", b"?->"]) {
        return false;
    }
    s.remove_at(close);
    s.remove_at(open);
    if open < s.len() && s.kind(open) == Kind::Whitespace && s.kind(open - 1) == Kind::Whitespace {
        s.remove_at(open);
    }
    true
}
