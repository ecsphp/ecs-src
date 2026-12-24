use crate::class_like::{MemberKind, members};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Writes a nullable type with a question mark: "int|null" -> "?int", or with
/// the syntax "union" as a union: "?int" -> "null|int".
#[derive(Clone, Copy, Default)]
pub struct NullableTypeDeclaration {
    pub union: bool,
}

impl Fixer for NullableTypeDeclaration {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\NullableTypeDeclarationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/NullableTypeDeclarationFixer.php")
    }

    fn priority(&self) -> i32 {
        2
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(syntax) = options.get("syntax").and_then(Value::as_str) {
            f.union = syntax == "union";
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        self.union || s.index().has_word(b"null")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let properties: Vec<usize> = members(s)
            .iter()
            .filter(|member| member.kind == MemberKind::Property)
            .map(|member| member.index)
            .collect();
        let functions = (0..s.len()).filter(|&i| s.is_any_keyword(Some(i), &[b"function", b"fn"]));
        let mut types: Vec<Vec<usize>> = properties.iter().map(|&i| property_type(s, i)).collect();
        for function in functions {
            types.extend(function_types(s, function));
        }
        types.retain(|ty| !ty.is_empty());
        types.sort_unstable();
        let mut changed = false;
        for ty in types.iter().rev() {
            changed |= if self.union {
                use_union(s, ty)
            } else {
                use_question_mark(s, ty)
            };
        }
        changed
    }
}

/// The tokens between the modifiers of the property and its variable.
fn property_type(s: &Stream, variable: usize) -> Vec<usize> {
    let before = (0..variable).rev().find(|&j| {
        s.is_property_modifier(j)
            || s.is_any_keyword(Some(j), &[b"abstract", b"final"])
            || s.is_any_punct(Some(j), &[b"{", b"}", b";"])
    });
    match before {
        Some(modifier) if s.kind(modifier) == Kind::Keyword => (modifier + 1..variable)
            .filter(|&j| !s.at(j).is_trivia())
            .collect(),
        _ => Vec::new(),
    }
}

/// The tokens of each parameter type and of the return type.
fn function_types(s: &Stream, function: usize) -> Vec<Vec<usize>> {
    let mut open = s.next_meaningful(function);
    if let Some(reference) = open.filter(|_| s.is_punct(open, b"&")) {
        open = s.next_meaningful(reference);
    }
    if let Some(name) = open.filter(|&name| matches!(s.kind(name), Kind::Ident | Kind::Keyword)) {
        open = s.next_meaningful(name);
    }
    let Some(open) = open.filter(|_| s.is_punct(open, b"(")) else {
        return Vec::new();
    };
    let Some(close) = s.match_forward(open) else {
        return Vec::new();
    };
    let mut types = parameter_types(s, open, close);
    types.push(return_type(s, close));
    types
}

fn parameter_types(s: &Stream, open: usize, close: usize) -> Vec<Vec<usize>> {
    let mut types = vec![Vec::new()];
    let mut has_variable = false;
    let mut j = open + 1;
    while j < close {
        let is_reference = s.is_punct(Some(j), b"&")
            && s.next_meaningful(j)
                .is_some_and(|n| s.kind(n) == Kind::Variable || s.is_punct(Some(n), b"..."));
        let is_modifier = (s.is_property_modifier(j)
            && !s.is_any_keyword(Some(j), &[b"static", b"var"]))
            || s.is_keyword(Some(j), b"final");
        if s.is_punct(Some(j), b",") {
            types.push(Vec::new());
            has_variable = false;
        } else if s.kind(j) == Kind::AttributeStart {
            j = s.attribute_end(j).unwrap_or(j);
        } else if has_variable || s.is_any_punct(Some(j), &[b"[", b"{"]) {
            // the default value or the hooks
            j = s.match_forward(j).unwrap_or(j);
        } else if s.kind(j) == Kind::Variable {
            has_variable = true;
        } else if !s.at(j).is_trivia()
            && !is_reference
            && !is_modifier
            && !s.is_punct(Some(j), b"...")
            && let Some(ty) = types.last_mut()
        {
            ty.push(j);
        }
        j += 1;
    }
    types
}

fn return_type(s: &Stream, close: usize) -> Vec<usize> {
    let mut colon = s.next_meaningful(close);
    if let Some(keyword) = colon.filter(|_| s.is_keyword(colon, b"use")) {
        colon = s
            .next_meaningful(keyword)
            .and_then(|open| s.match_forward(open))
            .and_then(|close| s.next_meaningful(close));
    }
    let Some(colon) = colon.filter(|_| s.is_punct(colon, b":")) else {
        return Vec::new();
    };
    (colon + 1..s.len())
        .take_while(|&j| !s.is_any_punct(Some(j), &[b"{", b";", b"=>"]))
        .filter(|&j| !s.at(j).is_trivia())
        .collect()
}

/// Rewrites the type when it is exactly null and one other type.
fn use_question_mark(s: &mut Stream, ty: &[usize]) -> bool {
    let is_null =
        |part: &[usize]| matches!(part, [i] if s.at(*i).value.eq_ignore_ascii_case(b"null"));
    let parts: Vec<&[usize]> = ty.split(|&i| s.is_punct(Some(i), b"|")).collect();
    let &[first, second] = parts.as_slice() else {
        return false;
    };
    let other = match (is_null(first), is_null(second)) {
        (false, true) => first,
        (true, false) => second,
        _ => return false,
    };
    if other.is_empty() || ty.iter().any(|&i| s.is_any_punct(Some(i), &[b"&", b"?"])) {
        return false;
    }
    let mut tokens = vec![Token::new(Kind::Punct, b"?")];
    tokens.extend(other.iter().map(|&i| s.at(i).clone()));
    replace_type(s, ty, tokens);
    true
}

/// Rewrites "?T" as "null|T".
fn use_union(s: &mut Stream, ty: &[usize]) -> bool {
    let name: Vec<u8> = ty.iter().flat_map(|&i| s.at(i).value.to_vec()).collect();
    let Some(name) = name.strip_prefix(b"?") else {
        return false;
    };
    if name.eq_ignore_ascii_case(b"null") || name.contains(&b'&') || name.contains(&b'|') {
        return false;
    }
    let mut tokens = vec![
        Token::new(Kind::Ident, b"null"),
        Token::new(Kind::Punct, b"|"),
    ];
    tokens.extend(ty[1..].iter().map(|&i| s.at(i).clone()));
    replace_type(s, ty, tokens);
    true
}

fn replace_type(s: &mut Stream, ty: &[usize], tokens: Vec<Token>) {
    let start = ty[0];
    s.replace_range(start, ty[ty.len() - 1], tokens);
    if s.kind(start - 1) != Kind::Whitespace && !s.is_punct(Some(start - 1), b"(") {
        s.insert_at(start, Token::new(Kind::Whitespace, b" "));
    }
}
