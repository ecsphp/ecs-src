use std::collections::BTreeMap;

use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpdoc_to_type::{
    ClassNames, Place, TypeOptions, annotations_of, function_doc, insert_all, local_types,
    native_type,
};
use crate::stream::Stream;
use crate::symbols::Symbols;
use crate::token::{Kind, Token};

/// Declares the type of "@return" as the return type.
#[derive(Clone, Default)]
pub struct PhpdocToReturnType {
    pub options: TypeOptions,
}

impl Fixer for PhpdocToReturnType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\PhpdocToReturnTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/PhpdocToReturnTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        13
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let options = self.options.with_config(options);
        Some(Box::new(PhpdocToReturnType { options }))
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
                } else if s.is_any_keyword(Some(i), &[b"function", b"fn"])
                    && let Some((at, tokens)) = return_type(s, i, &names, &excluded)
                {
                    inserts.insert(at, tokens);
                }
            }
        }
        insert_all(s, inserts)
    }
}

/// The type for the function at i, and the index to insert it at.
fn return_type(
    s: &Stream,
    i: usize,
    names: &ClassNames,
    excluded: &[Vec<u8>],
) -> Option<(usize, Vec<Token>)> {
    let name = s.next_meaningful(i)?;
    let has_no_type = s.kind(name) == Kind::Ident
        && matches!(
            s.at(name).value.to_ascii_lowercase().as_slice(),
            b"__construct" | b"__destruct" | b"__clone"
        );
    if has_no_type {
        return None;
    }
    let annotations = annotations_of(&s.at(function_doc(s, i)?).value, &[b"return"]);
    let [annotation] = &annotations[..] else {
        return None;
    };
    let ty = native_type(annotation.types()?, Place::Return, names)?;
    if excluded.contains(&ty.name) || !ty.accepts_body(s, i, names) {
        return None;
    }
    let end = signature_end(s, i)?;
    if s.is_punct(s.next_meaningful(end), b":") {
        return None;
    }
    let mut tokens = vec![
        Token::new(Kind::Punct, b":"),
        Token::new(Kind::Whitespace, b" "),
    ];
    tokens.extend(ty.tokens()?);
    Some((end + 1, tokens))
}

/// The last ")" before the return type of the function at i.
pub(super) fn signature_end(s: &Stream, i: usize) -> Option<usize> {
    let close = s.match_forward(s.next_punct(i, &[b"("])?)?;
    let variables = s
        .next_meaningful(close)
        .filter(|&next| s.is_keyword(Some(next), b"use"))
        .and_then(|next| s.next_meaningful(next))
        .filter(|&open| s.is_punct(Some(open), b"("));
    Some(
        variables
            .and_then(|open| s.match_forward(open))
            .unwrap_or(close),
    )
}
