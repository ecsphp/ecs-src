use super::slevomat_long_type_hints::{column, expand_tabs, first_eol};
use crate::calls::relex;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::imports::resolve;
use crate::json::Value;
use crate::option_values::string_list;
use crate::phpcs::spaces_to_tabs;
use crate::phpdoc_parser::{DocTag, DocType, TypeKind, tags};
use crate::signatures::{is_closure, parameters, return_hint};
use crate::stream::Stream;
use crate::token::Kind;

/// Writes array types in doc comments as generics: "Foo[]" -> "array<Foo>".
#[derive(Clone, Default)]
pub struct DisallowArrayTypeHintSyntax {
    /// Full class names, with the first "\", that take the place of "array"
    /// in a union with them: "Foo[]|Collection" -> "Collection<Foo>".
    pub traversable_type_hints: Vec<Vec<u8>>,
}

impl Fixer for DisallowArrayTypeHintSyntax {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\DisallowArrayTypeHintSyntaxSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/DisallowArrayTypeHintSyntaxSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let hints = string_list(options, "traversableTypeHints").unwrap_or_default();
        let rooted = |hint: String| match hint.starts_with('\\') {
            true => hint.into_bytes(),
            false => format!("\\{hint}").into_bytes(),
        };
        Some(Box::new(DisallowArrayTypeHintSyntax {
            traversable_type_hints: hints.into_iter().map(rooted).collect(),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let eol = first_eol(s);
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment || !s.at(i).value.contains(&b'[') {
                continue;
            }
            let column = column(s, i);
            // PHP_CodeSniffer stops after two changes of one comment
            for _ in 0..2 {
                let doc = expand_tabs(&s.at(i).value, column, eol);
                let Some(fixed) = self.to_generic(s, i, &doc) else {
                    break;
                };
                s.set_value(i, spaces_to_tabs(&fixed));
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

impl DisallowArrayTypeHintSyntax {
    /// Changes the first array type.
    fn to_generic(&self, s: &Stream, i: usize, doc: &[u8]) -> Option<Vec<u8>> {
        let tags = tags(doc)?;
        let tag = tags.iter().find(|tag| tag.array.is_some())?;
        let (array, union) = tag.array.as_ref()?;
        let of_union = union.as_ref().and_then(|union| {
            let is_traversable = |name: &[u8]| {
                matches!(name, b"array" | b"iterable")
                    || (!self.traversable_type_hints.is_empty()
                        && self.traversable_type_hints.contains(&resolve(s, i, name)))
            };
            let list = union
                .members
                .iter()
                .find(|t| t.kind == TypeKind::Name && is_traversable(&t.text))?;
            (union.members.len() == 2).then_some((union, list.text.clone()))
        });
        let (target, name) = of_union.unwrap_or_else(|| {
            let hint = native_hint(s, i, doc, tag, array);
            (array, hint.unwrap_or_else(|| b"array".to_vec()))
        });
        let types = generic(&name, array);
        Some([&doc[..target.range.start], &types, &doc[target.range.end..]].concat())
    }
}

fn generic(name: &[u8], array: &DocType) -> Vec<u8> {
    let inner = &array.members[0];
    let inner = match inner.kind {
        TypeKind::Array => generic(b"array", inner),
        _ => inner.text.clone(),
    };
    [name, b"<", &inner, b">"].concat()
}

/// The native type of what the tag is about, when it can have type arguments.
fn native_hint(s: &Stream, i: usize, doc: &[u8], tag: &DocTag, array: &DocType) -> Option<Vec<u8>> {
    if tag.doc_type.as_ref()?.range != array.range {
        return None;
    }
    let name = &doc[tag.name.clone()];
    let is_param = name.ends_with(b"param");
    if !is_param && !name.ends_with(b"return") {
        return None;
    }
    let function = (i + 1..s.len()).find(|&j| s.is_any_keyword(Some(j), &[b"function", b"fn"]))?;
    if s.is_keyword(Some(function), b"fn") || is_closure(s, function) {
        return None;
    }
    let hint = if is_param {
        let variable = &doc[tag.variable.clone()?];
        let parameters = parameters(s, function);
        let parameter = parameters
            .into_iter()
            .rfind(|p| s.at(p.variable).value == variable)?;
        parameter.hint?
    } else {
        return_hint(s, function)?
    };
    let types = hint
        .strip_prefix(b"?")
        .unwrap_or(&hint)
        .to_ascii_lowercase();
    let is_scalar = matches!(
        types.as_slice(),
        b"mixed"
            | b"object"
            | b"callable"
            | b"string"
            | b"int"
            | b"float"
            | b"bool"
            | b"true"
            | b"false"
            | b"null"
            | b"void"
            | b"never"
    );
    let is_name = |c: &u8| !matches!(c, b'|' | b'&' | b'(' | b')');
    (!is_scalar && types.iter().all(is_name)).then_some(hint)
}
