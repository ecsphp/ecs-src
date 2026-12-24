use std::collections::BTreeMap;

use crate::class_like::body_open;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpdoc_to_type::{
    ClassNames, NativeType, Place, TypeOptions, annotations_of, insert_all, local_types,
    native_type,
};
use crate::stream::Stream;
use crate::symbols::Symbols;
use crate::token::{Kind, Token};

/// Declares the type of "@var" for a property without one.
#[derive(Clone, Default)]
pub struct PhpdocToPropertyType {
    pub options: TypeOptions,
}

impl Fixer for PhpdocToPropertyType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\PhpdocToPropertyTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/PhpdocToPropertyTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        8
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let options = self.options.with_config(options);
        Some(Box::new(PhpdocToPropertyType { options }))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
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
                } else if s.is_any_keyword(Some(i), &[b"class", b"trait"]) && !s.is_member_name(i) {
                    fix_class(s, i, &names, &excluded, &mut inserts);
                }
            }
        }
        insert_all(s, inserts)
    }
}

fn fix_class(
    s: &Stream,
    class: usize,
    names: &ClassNames,
    excluded: &[Vec<u8>],
    inserts: &mut BTreeMap<usize, Vec<Token>>,
) {
    let Some(open) = body_open(s, class) else {
        return;
    };
    let mut i = open;
    let end = s.match_forward(open).unwrap_or(open);
    while i < end {
        if s.is_keyword(Some(i), b"function") {
            let Some(body) = s.next_punct(i, &[b"{", b";"]) else {
                return;
            };
            i = s.match_forward(body).unwrap_or(body);
        } else if s.kind(i) == Kind::DocComment
            && let Some((first, last)) = untyped_properties(s, i)
        {
            let tokens = property_type(s, i, first, last, names)
                .filter(|ty| !excluded.contains(&ty.name))
                .and_then(|ty| ty.tokens());
            if let Some(mut tokens) = tokens {
                tokens.push(Token::new(Kind::Whitespace, b" "));
                inserts.entry(first).or_insert(tokens);
                i = last;
            }
        }
        i += 1;
    }
}

/// The first and last variable of the properties without a type after the doc
/// comment at i.
fn untyped_properties(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let modifiers: &[&[u8]] = &[b"private", b"protected", b"public", b"static", b"var"];
    let mut first = s.next_meaningful(i)?;
    while s.is_any_keyword(Some(first), modifiers) {
        first = s.next_meaningful(first)?;
    }
    if s.kind(first) != Kind::Variable {
        return None;
    }
    let end = s.next_punct(first, &[b";", b"{"])?;
    let last = (first..end).rev().find(|&j| s.kind(j) == Kind::Variable)?;
    Some((first, last))
}

/// The type that the annotations give to each of the properties.
fn property_type(
    s: &Stream,
    doc: usize,
    first: usize,
    last: usize,
    names: &ClassNames,
) -> Option<NativeType> {
    let is_variable = |&i: &usize| s.kind(i) == Kind::Variable;
    let properties: Vec<usize> = (first..=last).filter(is_variable).collect();
    let mut types: Vec<Option<NativeType>> = vec![None; properties.len()];
    for annotation in annotations_of(&s.at(doc).value, &[b"var"]) {
        let at = match annotation.variable() {
            Some(name) => properties.iter().position(|&i| s.at(i).value == name),
            None => (properties.len() == 1).then_some(0),
        };
        let Some(at) = at else {
            continue;
        };
        let ty = annotation
            .types()
            .and_then(|types| native_type(types, Place::Property, names));
        if let Some(ty) = ty {
            if types[at].as_ref().is_some_and(|other| *other != ty) {
                return None;
            }
            types[at] = Some(ty);
        }
    }
    let ty = types[0].clone()?;
    let fits = properties.iter().zip(&types).all(|(&i, other)| {
        other.as_ref() == Some(&ty) && ty.accepts_default(s, i, Place::Property)
    });
    fits.then_some(ty)
}
