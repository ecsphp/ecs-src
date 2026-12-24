use crate::doc_lines::{annotations, split_lines};
use crate::doc_types::{tag_of, types_range};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpdoc_to_type::body_of;
use crate::stream::Stream;
use crate::token::{Kind, Token};

use super::phpdoc_to_return_type::signature_end;

/// Declares "void" for a function that returns nothing: "function a(): void {}".
/// Without fix_lambda it keeps closures as they are.
#[derive(Clone, Copy)]
pub struct VoidReturn {
    pub fix_lambda: bool,
}

impl Default for VoidReturn {
    fn default() -> Self {
        VoidReturn { fix_lambda: true }
    }
}

impl Fixer for VoidReturn {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\VoidReturnFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/VoidReturnFixer.php")
    }

    fn priority(&self) -> i32 {
        5
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(fix_lambda) = options.get("fix_lambda").and_then(Value::as_bool) {
            f.fix_lambda = fix_lambda;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.is_keyword(Some(i), b"function")
                && (self.fix_lambda || !is_lambda(s, i))
                && let Some(end) = void_signature(s, i)
            {
                s.insert_slice_at(
                    end + 1,
                    vec![
                        Token::new(Kind::Punct, b":"),
                        Token::new(Kind::Whitespace, b" "),
                        Token::new(Kind::Ident, b"void"),
                    ],
                );
                changed = true;
            }
        }
        changed
    }
}

/// "function (" or "function &("
fn is_lambda(s: &Stream, i: usize) -> bool {
    let mut next = s.next_meaningful(i);
    if s.is_punct(next, b"&") {
        next = next.and_then(|reference| s.next_meaningful(reference));
    }
    s.is_punct(next, b"(")
}

/// The end of the signature of the function at i, when it should return void.
fn void_signature(s: &Stream, i: usize) -> Option<usize> {
    if s.next_meaningful(i)
        .is_some_and(|name| returns_by_contract(s, name))
    {
        return None;
    }
    let body = s.next_punct(i, &[b"{", b";"])?;
    let end = signature_end(s, i).filter(|&end| end < body)?;
    if s.is_punct(s.next_meaningful(end), b":") {
        return None;
    }
    let returns = documented_returns(s, i);
    let is_void = if s.is_punct(Some(body), b";") {
        returns.contains(&true)
    } else {
        let body = body_of(s, i);
        !returns.contains(&false) && !body.returns_value && !body.yields
    };
    is_void.then_some(end)
}

/// The magic method cannot be void.
fn returns_by_contract(s: &Stream, name: usize) -> bool {
    s.kind(name) == Kind::Ident
        && matches!(
            s.at(name).value.to_ascii_lowercase().as_slice(),
            b"__clone"
                | b"__construct"
                | b"__debuginfo"
                | b"__destruct"
                | b"__isset"
                | b"__serialize"
                | b"__set_state"
                | b"__sleep"
                | b"__tostring"
        )
}

/// Whether each "@return" of the function at i is void.
fn documented_returns(s: &Stream, i: usize) -> Vec<bool> {
    let modifiers: &[&[u8]] = &[
        b"abstract",
        b"final",
        b"private",
        b"protected",
        b"public",
        b"static",
    ];
    let mut doc = s.prev_non_whitespace(i);
    while let Some(at) = doc {
        if let Some(start) = s.attribute_start_of(at) {
            doc = s.prev_non_whitespace(start);
        } else if s.is_any_keyword(doc, modifiers) {
            doc = s.prev_non_whitespace(at);
        } else {
            break;
        }
    }
    let Some(doc) = doc.filter(|&doc| s.kind(doc) == Kind::DocComment) else {
        return Vec::new();
    };
    let lines = split_lines(&s.at(doc).value);
    annotations(&lines)
        .iter()
        .filter(|annotation| tag_of(&lines[annotation.start]) == b"return")
        .map(|annotation| {
            let content = lines[annotation.start..=annotation.end].concat();
            types_range(&content, b"return")
                .is_some_and(|(start, end)| &content[start..end] == b"void")
        })
        .collect()
}
