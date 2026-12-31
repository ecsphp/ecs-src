use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts the operator of a lone increment first: "$i++;" -> "++$i;", or with
/// style "post" last.
#[derive(Clone, Copy, Default)]
pub struct IncrementStyle {
    pub post: bool,
}

impl Fixer for IncrementStyle {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Operator\IncrementStyleFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Operator/IncrementStyleFixer.php")
    }

    fn priority(&self) -> i32 {
        15
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(style) = options.get("style").and_then(Value::as_str) {
            f.post = style == "post";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.post {
            return to_post(s);
        }
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.is_any_punct(Some(i), &[b"++", b"--"])
                || !s.is_any_punct(s.next_meaningful(i), &[b";", b")"])
            {
                continue;
            }
            if !follows_operand(s, i) {
                continue;
            }
            let Some(start) = operand_start(s, i).filter(|&start| starts_statement(s, start))
            else {
                continue;
            };
            let operator: Token = s.at(i).clone();
            s.remove_and_merge_space(i);
            s.insert_at(start, operator);
            changed = true;
        }
        changed
    }
}

/// Not the call in "foo()++"
fn follows_operand(s: &Stream, i: usize) -> bool {
    s.prev_meaningful(i).is_some_and(|p| {
        matches!(s.kind(p), Kind::Ident | Kind::Variable) || s.is_any_punct(Some(p), &[b"]", b"}"])
    })
}

/// The first token of the variable, property or offset that ends before i.
fn operand_start(s: &Stream, i: usize) -> Option<usize> {
    let mut j = i;
    loop {
        j = s.prev_meaningful(j)?;
        if s.kind(j) == Kind::Variable {
            break;
        }
        if s.is_any_punct(Some(j), &[b")", b"]", b"}"]) {
            j = s.match_backward(j)?;
        } else if s.kind(j) != Kind::Ident
            && !s.is_keyword(Some(j), b"static")
            && !s.is_any_punct(Some(j), &[b"->", b"?->", b"::", b"\\"])
        {
            return None;
        }
    }
    let Some(prev) = s.prev_meaningful(j) else {
        return Some(j);
    };
    if s.at(prev).is(Kind::Variable, b"$") {
        return operand_start(s, j);
    }
    if s.is_any_punct(Some(prev), &[b"->", b"?->"]) {
        return operand_start(s, prev);
    }
    if !s.is_punct(Some(prev), b"::") {
        return Some(j);
    }
    let is_class_name = |k: usize| s.kind(k) == Kind::Ident || s.is_keyword(Some(k), b"static");
    if !s.prev_meaningful(prev).is_some_and(is_class_name) {
        return operand_start(s, prev);
    }
    let before = (0..prev)
        .rev()
        .find(|&k| !is_class_name(k) && !s.is_punct(Some(k), b"\\"))?;
    s.next_meaningful(before)
}

fn starts_statement(s: &Stream, start: usize) -> bool {
    s.prev_meaningful(start).is_some_and(|p| is_boundary(s, p))
}

/// Moves the operator of a lone pre-increment behind its operand.
fn to_post(s: &mut Stream) -> bool {
    let mut changed = false;
    for i in (0..s.len()).rev() {
        if !s.is_any_punct(Some(i), &[b"++", b"--"]) || is_successor(s, i) {
            continue;
        }
        if !s.prev_meaningful(i).is_some_and(|p| is_boundary(s, p)) {
            continue;
        }
        let Some(end) = operand_end(s, i) else {
            continue;
        };
        if !s.is_any_punct(s.next_meaningful(end), &[b";", b")"]) {
            continue;
        }
        let mut at = end + 1;
        while at < s.len() && s.kind(at) == Kind::Whitespace {
            at += 1;
        }
        // no operand, as in "foo()++": the operator would stay put
        if at == i + 1 {
            continue;
        }
        let operator: Token = s.at(i).clone();
        s.insert_at(at, operator);
        s.remove_and_merge_space(i);
        changed = true;
    }
    changed
}

/// A statement can start after the token at p. A cast like "(int)" is a part of
/// the expression.
fn is_boundary(s: &Stream, p: usize) -> bool {
    let ends_cast = || {
        s.is_punct(Some(p), b")")
            && s.match_backward(p)
                .is_some_and(|open| s.is_cast_paren(open))
    };
    s.kind(p) == Kind::OpenTag
        || (s.is_any_punct(Some(p), &[b";", b"{", b"}", b")"]) && !ends_cast())
}

/// The operator at i follows its operand: TokensAnalyzer::isUnarySuccessorOperator.
fn is_successor(s: &Stream, i: usize) -> bool {
    let Some(p) = s.prev_meaningful(i) else {
        return false;
    };
    match s.kind(p) {
        Kind::Ident | Kind::Variable => true,
        Kind::Punct if s.at(p).value == b"]" => true,
        Kind::Punct if s.at(p).value == b"}" => s
            .match_backward(p)
            .is_some_and(|open| is_dynamic_brace(s, open)),
        _ => false,
    }
}

/// The "{" at i opens "${...}" or "->{...}".
fn is_dynamic_brace(s: &Stream, i: usize) -> bool {
    s.prev_meaningful(i).is_some_and(|p| {
        s.at(p).is(Kind::Variable, b"$") || s.is_any_punct(Some(p), &[b"->", b"?->"])
    })
}

fn is_class_name_part(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Ident || s.is_keyword(Some(i), b"static")
}

/// The last token of the operand after the pre-increment at i:
/// IncrementStyleFixer::findEnd.
fn operand_end(s: &Stream, mut i: usize) -> Option<usize> {
    let mut next = s.next_meaningful(i);
    while let Some(n) = next {
        let opens = s.is_any_punct(Some(n), &[b"(", b"["])
            || (s.is_punct(Some(n), b"{") && is_dynamic_brace(s, n));
        let at = if opens {
            s.match_forward(n)?
        } else if s.kind(n) != Kind::Variable
            && !is_class_name_part(s, n)
            && !s.is_punct(Some(n), b"\\")
        {
            break;
        } else {
            n
        };
        i = at;
        next = s.next_meaningful(at);
    }
    let Some(n) = next else {
        return Some(i);
    };
    if s.is_any_punct(Some(n), &[b"->", b"?->"]) {
        return operand_end(s, n);
    }
    if s.is_punct(Some(n), b"::") {
        return operand_end(s, s.next_meaningful(n)?);
    }
    Some(i)
}
