use std::collections::BTreeMap;

use crate::array_items::top_level;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpdoc_to_type::{
    Annotation, ClassNames, Place, TypeOptions, annotations_of, function_doc, insert_all,
    local_types, native_type,
};
use crate::stream::Stream;
use crate::symbols::Symbols;
use crate::token::{Kind, Token};

/// Declares the type of "@param" for a parameter without one.
#[derive(Clone, Default)]
pub struct PhpdocToParamType {
    pub options: TypeOptions,
}

impl Fixer for PhpdocToParamType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\PhpdocToParamTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/PhpdocToParamTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        8
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let options = self.options.with_config(options);
        Some(Box::new(PhpdocToParamType { options }))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_any_word(&[b"function", b"fn"])
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if !s.tokens().iter().any(|t| t.kind == Kind::DocComment) {
            return false;
        }
        let symbols = Symbols::new(s);
        let mut inserts = BTreeMap::new();
        for scope in &symbols.scopes {
            let names = ClassNames::new(&symbols, scope, &self.options);
            let mut excluded = Vec::new();
            for i in scope.start..=scope.end {
                if s.kind(i) == Kind::DocComment {
                    excluded.extend(local_types(&s.at(i).value));
                } else if let Some((doc, open)) = documented_parameters(s, i) {
                    let annotations = annotations_of(&s.at(doc).value, &[b"param"]);
                    inserts.extend(annotations.iter().filter_map(|annotation| {
                        param_type(s, open, annotation, &names, &excluded)
                    }));
                }
            }
        }
        insert_all(s, inserts)
    }
}

/// The doc comment and the "(" of the function at i.
fn documented_parameters(s: &Stream, i: usize) -> Option<(usize, usize)> {
    if !s.is_any_keyword(Some(i), &[b"function", b"fn"]) {
        return None;
    }
    let name = s.next_meaningful(i)?;
    let has_no_type = s.kind(name) == Kind::Ident
        && matches!(
            s.at(name).value.to_ascii_lowercase().as_slice(),
            b"__clone" | b"__destruct"
        );
    if has_no_type {
        return None;
    }
    Some((function_doc(s, i)?, s.next_punct(i, &[b"("])?))
}

/// The type for the parameter of the annotation, and the index to insert it at.
fn param_type(
    s: &Stream,
    open: usize,
    annotation: &Annotation,
    names: &ClassNames,
    excluded: &[Vec<u8>],
) -> Option<(usize, Vec<Token>)> {
    let ty = native_type(annotation.types()?, Place::Param, names)?;
    if excluded.contains(&ty.name) {
        return None;
    }
    // ArrayAccess accepts any offset
    if ty.name != b"mixed" && names_array_access(s, open) {
        return None;
    }
    let name = annotation.variable()?;
    let variable = (open + 1..s.match_forward(open)?)
        .find(|&i| s.kind(i) == Kind::Variable && s.at(i).value == name)?;
    if !ty.accepts_default(s, variable, Place::Param) {
        return None;
    }
    let position = top_level(s, open, variable)
        .filter(|&i| s.is_punct(Some(i), b","))
        .count();
    if let Some(needed) = magic_param_type(s, open, position)
        && !ty
            .parts()
            .iter()
            .any(|part| part == needed || part == b"mixed")
    {
        return None;
    }
    let mut start = variable;
    let mut prev = s.prev_meaningful(start)?;
    if s.is_punct(Some(prev), b"&") {
        start = prev;
        prev = s.prev_meaningful(start)?;
    }
    if !s.is_any_punct(Some(prev), &[b",", b"("]) {
        return None; // a type, a modifier or "..."
    }
    let mut tokens = ty.tokens()?;
    tokens.push(Token::new(Kind::Whitespace, b" "));
    Some((start, tokens))
}

/// The "(" at open follows the name of a method of ArrayAccess.
fn names_array_access(s: &Stream, open: usize) -> bool {
    s.prev_meaningful(open).is_some_and(|name| {
        matches!(
            s.at(name).value.to_ascii_lowercase().as_slice(),
            b"offsetexists" | b"offsetget" | b"offsetset" | b"offsetunset"
        )
    })
}

/// The type that PHP wants for a parameter of the magic method before open.
fn magic_param_type(s: &Stream, open: usize, position: usize) -> Option<&'static [u8]> {
    let name = s.at(s.prev_meaningful(open)?).value.to_ascii_lowercase();
    match (name.as_slice(), position) {
        (b"__call" | b"__callstatic" | b"__get" | b"__set" | b"__isset" | b"__unset", 0) => {
            Some(b"string")
        }
        (b"__call" | b"__callstatic", 1) | (b"__unserialize" | b"__set_state", 0) => Some(b"array"),
        _ => None,
    }
}
