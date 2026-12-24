use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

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
    let mut i = 0;
    while i < s.len() {
        if elements.constant && s.is_keyword(Some(i), b"const") {
            changed |= fix_constant(s, i);
            i += 1;
            continue;
        }
        if s.kind(i) != Kind::Variable {
            i += 1;
            continue;
        }
        let Some(p) = s
            .prev_non_whitespace(i)
            .filter(|&p| s.is_type_name(p) && declares_type(s, i, p))
            .filter(|_| match s.enclosing_parameter_list(i) {
                Some(_) => elements.function,
                None => elements.property,
            })
        else {
            i += 1;
            continue;
        };
        if p + 1 == i {
            s.insert_at(i, Token::new(Kind::Whitespace, b" "));
            i += 1;
            changed = true;
        } else if s.is_inline_space(i - 1) && s.at(i - 1).value != b" " {
            s.set_value(i - 1, b" ");
            changed = true;
        }
        i += 1;
    }
    changed
}

fn declares_type(s: &Stream, variable: usize, type_end: usize) -> bool {
    s.enclosing_parameter_list(variable).is_some()
        || s.before_type(type_end)
            .is_some_and(|b| s.is_property_modifier(b))
}

/// The space between the type and the name of the constant declared at i.
fn fix_constant(s: &mut Stream, i: usize) -> bool {
    let Some(eq) = s
        .next_punct(i, &[b"=", b";"])
        .filter(|&j| s.is_punct(Some(j), b"="))
    else {
        return false;
    };
    let Some(name) = s
        .prev_non_whitespace(eq)
        .filter(|&n| s.kind(n) == Kind::Ident)
    else {
        return false;
    };
    let Some(type_end) = s
        .prev_non_whitespace(name)
        .filter(|&t| t != i && s.is_type_name(t))
    else {
        return false;
    };
    if type_end + 1 == name {
        s.insert_at(name, Token::new(Kind::Whitespace, b" "));
        return true;
    }
    if type_end + 2 == name && s.is_inline_space(name - 1) && s.at(name - 1).value != b" " {
        s.set_value(name - 1, b" ");
        return true;
    }
    false
}
