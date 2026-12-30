use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the whitespace between a unary operator and its operand:
/// "$i ++" -> "$i++", "! $a" -> "!$a". With only_dec_inc only around "++" and "--".
#[derive(Clone, Copy, Default)]
pub struct UnaryOperatorSpaces {
    pub only_dec_inc: bool,
}

impl Fixer for UnaryOperatorSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\UnaryOperatorSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/UnaryOperatorSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("only_dec_inc").and_then(Value::as_bool) {
            f.only_dec_inc = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            // a removal below only shifts tokens at or after i
            if s.kind(i) != Kind::Punct {
                continue;
            }
            if is_successor(s, i) {
                if s.kind(i - 1) == Kind::Whitespace && !s.at(i - 2).is_comment() {
                    s.remove_at(i - 1);
                    changed = true;
                }
            } else if i + 1 < s.len()
                && s.kind(i + 1) == Kind::Whitespace
                && (!self.only_dec_inc || is_inc_dec(&s.at(i).value))
                && is_predecessor(s, i)
            {
                s.remove_at(i + 1);
                changed = true;
            }
        }
        changed
    }
}

fn is_inc_dec(v: &[u8]) -> bool {
    v == b"++" || v == b"--"
}

/// TokensAnalyzer::isUnarySuccessorOperator
pub(super) fn is_successor(s: &Stream, i: usize) -> bool {
    if !is_inc_dec(&s.at(i).value) {
        return false;
    }
    s.prev_meaningful(i).is_some_and(|p| match s.kind(p) {
        Kind::Variable | Kind::Ident => true,
        Kind::Punct => s.at(p).value == b"]" || is_dynamic_brace_close(s, p),
        _ => false,
    })
}

/// TokensAnalyzer::isUnaryPredecessorOperator
pub(super) fn is_predecessor(s: &Stream, i: usize) -> bool {
    let v = s.at(i).value.as_slice();
    match v {
        b"++" | b"--" => return !is_successor(s, i),
        b"!" | b"~" | b"@" => return true,
        // "strlen(...)" has no operand
        b"..." => return !s.is_punct(s.next_meaningful(i), b")"),
        b"+" | b"-" | b"&" => {}
        _ => return false,
    }
    let Some(p) = s.prev_meaningful(i) else {
        return true;
    };
    let prev = s.at(p);
    let ends_operand = match prev.kind {
        Kind::Variable | Kind::Ident | Kind::Number => true,
        // T_END_HEREDOC does not count as the end of an operand
        Kind::String => prev.closes_string() && !prev.ends_heredoc(),
        Kind::Punct => match prev.value.as_slice() {
            b"]" | b"}" | b"++" | b"--" => true,
            // a cast is a single token in PHP, after which the operator is unary
            b")" => s
                .match_backward(p)
                .is_none_or(|open| !s.is_cast_paren(open)),
            _ => false,
        },
        _ => false,
    };
    if !ends_operand {
        return true;
    }
    // "A & B" is a type, "A &$b" a parameter
    v == b"&"
        && prev.kind == Kind::Ident
        && s.next_meaningful(i)
            .is_some_and(|n| s.kind(n) == Kind::Variable || s.is_punct(Some(n), b"..."))
        && is_in_function_header(s, i)
}

/// "Type & $param": a by-reference parameter after its type.
fn is_in_function_header(s: &Stream, i: usize) -> bool {
    for j in (0..i).rev() {
        let t = s.at(j);
        if t.kind == Kind::OpenTag
            || (t.kind == Kind::Punct && matches!(t.value.as_slice(), b";" | b"{" | b"}" | b"=>"))
        {
            return false;
        }
        if s.is_keyword(Some(j), b"fn") || s.is_keyword(Some(j), b"function") {
            return true;
        }
    }
    false
}

/// The "}" at i closes a dynamic property, variable or index brace:
/// "$a->{$b}", "${$b}", "$a{0}", "$a->b{0}", "$a[0]{1}".
pub(super) fn is_dynamic_brace_close(s: &Stream, i: usize) -> bool {
    if !s.is_punct(Some(i), b"}") {
        return false;
    }
    let Some(p) = s.match_backward(i).and_then(|open| s.prev_meaningful(open)) else {
        return false;
    };
    match s.kind(p) {
        Kind::Variable => true,
        Kind::Ident => {
            let before = s.prev_meaningful(p);
            s.is_punct(before, b"->") || s.is_punct(before, b"?->")
        }
        Kind::Punct => {
            matches!(
                s.at(p).value.as_slice(),
                b"->" | b"?->" | b"::" | b"$" | b"]"
            ) || is_dynamic_brace_close(s, p)
        }
        _ => false,
    }
}
