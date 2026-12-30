use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Puts a single space between the type of a parameter or property and its
/// variable: "int  $x" -> "int $x". The elements "function", "property" and
/// "constant" say where.
#[derive(Clone, Copy)]
pub struct TypeDeclarationSpaces {
    pub function: bool,
    pub property: bool,
    pub constant: bool,
}

impl Default for TypeDeclarationSpaces {
    fn default() -> Self {
        TypeDeclarationSpaces {
            function: true,
            property: true,
            constant: false,
        }
    }
}

impl Fixer for TypeDeclarationSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Whitespace/TypeDeclarationSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(elements) = options.get("elements").and_then(Value::as_array) {
            let has = |name: &str| elements.iter().any(|e| e.as_str() == Some(name));
            f.function = has("function");
            f.property = has("property");
            f.constant = has("constant");
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_spaces(s, self)
    }
}

/// TypeDeclarationSpaces for parameters only, as the deprecated
/// FunctionTypehintSpaceFixer configures it.
pub struct TypeDeclarationSpacesInFunctions;

impl Fixer for TypeDeclarationSpacesInFunctions {
    fn name(&self) -> &'static str {
        TypeDeclarationSpaces::default().name()
    }

    fn source_url(&self) -> String {
        TypeDeclarationSpaces::default().source_url()
    }

    fn priority(&self) -> i32 {
        TypeDeclarationSpaces::default().priority()
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let in_functions = TypeDeclarationSpaces {
            function: true,
            property: false,
            constant: false,
        };
        fix_spaces(s, &in_functions)
    }
}

fn fix_spaces(s: &mut Stream, elements: &TypeDeclarationSpaces) -> bool {
    let mut changed = false;
    for i in (1..s.len()).rev() {
        let type_end = if elements.constant && s.is_keyword(Some(i), b"const") {
            constant_type_end(s, i)
        } else if s.kind(i) == Kind::Variable {
            variable_type_end(s, i, elements)
        } else {
            None
        };
        if let Some(type_end) = type_end {
            changed |= s.ensure_blank_at(type_end + 1);
        }
    }
    changed
}

/// The last token of the type of the parameter or property at i.
fn variable_type_end(s: &Stream, i: usize, elements: &TypeDeclarationSpaces) -> Option<usize> {
    let mut end = s.prev_meaningful(i)?;
    let is_typed = |end: usize| {
        s.is_type_name(end)
            || (s.is_punct(Some(end), b")")
                && s.match_backward(end)
                    .is_some_and(|open| s.is_intersection_group(open)))
    };
    if s.is_any_punct(Some(end), &[b"&", b"...", b")"]) || is_typed(end) {
        while s.is_any_punct(Some(end), &[b"&", b"..."]) {
            end = s.prev_meaningful(end)?;
        }
        if is_typed(end) && s.enclosing_parameter_list(i).is_some() {
            return elements.function.then_some(end);
        }
    }
    if !elements.property || !s.in_class_like_body(i) {
        return None;
    }
    if s.is_punct(Some(end), b",") && s.enclosing_parameter_list(i).is_none() {
        // "public $a, $b": the "$a," is the type for PHP-CS-Fixer
        return is_property_list(s, end).then_some(end);
    }
    if s.is_keyword(Some(end), b"static") && !s.is_punct(s.prev_meaningful(end), b"|") {
        return None;
    }
    let mut start = end;
    while s.is_type_part(start) || is_typed(start) {
        start = if s.is_punct(Some(start), b")") {
            s.match_backward(start)?
        } else {
            start
        };
        start = s.prev_meaningful(start)?;
    }
    let is_modifier = s.is_property_modifier(start) || s.is_keyword(Some(start), b"final");
    (start != end && is_modifier).then_some(end)
}

/// The "," at i separates properties of one statement.
fn is_property_list(s: &Stream, i: usize) -> bool {
    let mut start = i;
    while let Some(prev) = s.prev_meaningful(start) {
        if s.is_any_punct(Some(prev), &[b";", b"{", b"}"]) {
            break;
        }
        start = s.match_backward(prev).unwrap_or(prev);
    }
    s.is_property_modifier(start) || s.is_keyword(Some(start), b"final")
}

/// The last token of the type of the constant declared at i.
fn constant_type_end(s: &Stream, i: usize) -> Option<usize> {
    let eq = s.next_punct(i, &[b"="])?;
    let name = s
        .prev_meaningful(eq)
        .filter(|&name| s.kind(name) == Kind::Ident)?;
    s.prev_meaningful(name)
        .filter(|&end| end != i && s.is_type_name(end))
}
