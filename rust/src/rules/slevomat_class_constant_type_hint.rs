use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::option_values::config_bool;
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::slevomat_phpdoc::{Annotation, Docs, TokType, Token, class_pointer, doc_open_before};
use crate::stream::Stream;
use crate::token::Kind;

use super::slevomat_type_hints_shared::{
    annotation_pointers, contains_just_two_types, contains_static_or_this, has_description,
    is_simple_unofficial, print_type, type_hint_equals_annotation, type_hint_from_one_type,
};

/// Adds the native type of a class constant's literal value and drops the
/// useless "@var" of class constants.
#[derive(Clone, Default)]
pub struct ClassConstantTypeHint {
    disable_native: bool,
    /// fixableNativeTypeHint: "yes" when empty, "private" or "no".
    fixable: String,
}

impl Fixer for ClassConstantTypeHint {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\ClassConstantTypeHintSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/ClassConstantTypeHintSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// Typed class constants need PHP 8.3.
    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = self.clone();
        rule.disable_native = config_bool(options, "enableNativeTypeHint") == Some(false);
        let fixable = options.get("fixableNativeTypeHint").and_then(Value::as_str);
        if let Some(fixable) = fixable.filter(|fixable| !fixable.is_empty()) {
            rule.fixable = fixable.to_string();
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            let d = Docs::new(f);
            for c in 0..f.len() {
                if !f.is_keyword(c, b"const") || class_pointer(f, c).is_none() {
                    continue;
                }
                if !self.disable_native {
                    native_type_hint(f, c, &self.fixable);
                }
                useless_annotation(f, &d, c);
            }
        })
    }
}

fn constant_name(f: &PhpcsFile, c: usize) -> Option<usize> {
    let eq = f.next(c + 1, |j| f.is(j, b"="))?;
    f.prev_effective(eq)
}

fn native_type_hint(f: &PhpcsFixer, c: usize, fixable: &str) {
    let Some(name) = constant_name(f, c) else {
        return;
    };
    if f.prev_effective(name) != Some(c) {
        return;
    }
    let eq = f.next_effective(name + 1);
    let mut value = eq.and_then(|eq| f.next_effective(eq + 1));
    if f.is(value, b"-") {
        value = value.and_then(|v| f.next_effective(v + 1));
    }
    let Some(type_hint) = value.and_then(|v| literal_type(f, v)) else {
        return;
    };
    if fixable == "no" || (fixable == "private" && !is_private(f, c)) {
        return;
    }
    f.changeset(|| f.add(c, format!(" {type_hint}").as_bytes()));
}

fn is_private(f: &PhpcsFile, c: usize) -> bool {
    let stop = |j: usize| f.is(j, b"{") || f.is(j, b"}") || f.is(j, b";");
    let found = (0..c)
        .rev()
        .find(|&j| f.is_keyword(j, b"private") || stop(j));
    found.is_some_and(|j| f.is_keyword(j, b"private"))
}

/// ClassConstantTypeHintSniff::$tokenToTypeHintMapping.
fn literal_type(f: &PhpcsFile, i: usize) -> Option<&'static str> {
    match f.kind(i) {
        Kind::Ident => {
            let lc = f.orig(i).to_ascii_lowercase();
            match lc.strip_prefix(b"\\").unwrap_or(&lc) {
                b"true" => Some("true"),
                b"false" => Some("false"),
                b"null" => Some("null"),
                _ => None,
            }
        }
        Kind::Number => Some(if is_float(f.orig(i)) { "float" } else { "int" }),
        Kind::String => {
            let t = &f.toks[i];
            (t.heredoc || !t.interpolated).then_some("string")
        }
        Kind::Punct => f.opens_short_array(i).then_some("array"),
        _ => None,
    }
}

/// A T_DNUMBER: a float literal or an integer too big for int.
fn is_float(v: &[u8]) -> bool {
    let lv: Vec<u8> = v
        .iter()
        .filter(|&&c| c != b'_')
        .map(u8::to_ascii_lowercase)
        .collect();
    if lv.starts_with(b"0x") || lv.starts_with(b"0b") {
        let radix = if lv[1] == b'x' { 16 } else { 2 };
        let digits = std::str::from_utf8(&lv[2..]).unwrap_or("");
        return u64::from_str_radix(digits, radix).is_err() || parse_int(&lv).is_none();
    }
    if lv.iter().any(|&c| c == b'.' || c == b'e') {
        return true;
    }
    parse_int(&lv).is_none()
}

/// Go's strconv.ParseInt(v, 0, 64) of an unsigned literal.
fn parse_int(v: &[u8]) -> Option<i64> {
    let (digits, radix) = if let Some(rest) = v.strip_prefix(b"0x") {
        (rest, 16)
    } else if let Some(rest) = v.strip_prefix(b"0b") {
        (rest, 2)
    } else if let Some(rest) = v.strip_prefix(b"0o") {
        (rest, 8)
    } else if v.len() > 1 && v[0] == b'0' {
        (&v[1..], 8)
    } else {
        (v, 10)
    };
    let digits = std::str::from_utf8(digits).ok()?;
    if digits.is_empty() || digits.starts_with(['+', '-']) {
        return None;
    }
    i64::from_str_radix(digits, radix).ok()
}

/// The doc comment check of ClassConstantTypeHint, which keeps an
/// annotation more specific than the constant's native type.
fn useless_annotation(f: &PhpcsFixer, d: &Docs, c: usize) {
    let Some(open) = doc_open_before(f, c) else {
        return;
    };
    let annotations = d.annotations(open, "@var");
    let Some(a) = annotations.first() else {
        return;
    };
    let Some(name) = constant_name(f, c) else {
        return;
    };
    if let Some(type_hint) = f.prev_effective(name)
        && type_hint != c
        && !is_annotation_useless(
            d,
            open,
            c,
            &String::from_utf8_lossy(f.content(type_hint)),
            a,
        )
    {
        return;
    }
    let Some(p) = d.parse(open) else {
        return;
    };
    let (start, end) = if !has_description(f, open) && annotations.len() == 1 {
        let line = f.line(open);
        let start = (0..open).rev().find(|&j| f.line(j) != line).unwrap_or(0);
        (start, p.close)
    } else {
        let (ann_start, ann_end) = annotation_pointers(f, &p, a.node);
        let is_line_break = |j: usize| f.doc(j) == Some(DocPart::Space) && f.content(j) == f.eol;
        let Some(start) = (0..ann_start).rev().find(|&j| is_line_break(j)) else {
            return;
        };
        (start, ann_end)
    };
    f.changeset(|| f.remove(start..end + 1));
}

/// AnnotationHelper::isAnnotationUseless of a typed class constant's "@var".
fn is_annotation_useless(d: &Docs, open: usize, c: usize, type_hint: &str, a: &Annotation) -> bool {
    let Some(p) = d.parse(open) else {
        return false;
    };
    let tree = &p.tree;
    if a.is_invalid(tree) {
        return false;
    }
    let value = tree.value(a.node);
    let Some(t) = tree.child(value, 0) else {
        return false;
    };
    let from = tree.node(t).end.map_or(0, |e| e + 1);
    if has_description_after(&p.toks, from, tree.node(value).end) {
        return false;
    }
    let tn = tree.node(t);
    if type_hint == "array" || type_hint == "iterable" {
        let lc = tn.name.to_ascii_lowercase();
        if tn.kind != "IdentifierTypeNode" || lc != "array" && lc != "iterable" {
            return false;
        }
    }
    if contains_static_or_this(tree, t) {
        return false;
    }
    if contains_just_two_types(tree, t) {
        return type_hint_equals_annotation(d, c, type_hint, &print_type(&p.toks, tree, t));
    }
    match tn.kind {
        "ObjectShapeNode"
        | "ConstTypeNode"
        | "GenericTypeNode"
        | "CallableTypeNode"
        | "ConditionalTypeNode"
        | "ConditionalTypeForParameterNode" => return false,
        "IdentifierTypeNode" => {
            let lc = tn.name.to_ascii_lowercase();
            if lc == "true" || lc == "false" || lc == "null" {
                return false;
            }
            if is_simple_unofficial(&lc) && tn.name != "object" && tn.name != "mixed" {
                return false;
            }
        }
        _ => {}
    }
    type_hint_equals_annotation(d, c, type_hint, &type_hint_from_one_type(&p.toks, tree, t))
}

/// A tag value with text after its type and variable.
fn has_description_after(toks: &[Token], from: usize, to: Option<usize>) -> bool {
    let Some(to) = to else {
        return false;
    };
    let mut variable = false;
    for tok in toks.iter().take(to + 1).skip(from) {
        match tok.t {
            TokType::HorizontalWs | TokType::PhpdocEol => continue,
            TokType::Variable | TokType::ThisVariable if !variable => {
                variable = true;
                continue;
            }
            _ => return true,
        }
    }
    false
}
