use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpdoc_types::rename_types;
use crate::stream::Stream;

/// Lowercases native types in phpdoc: "@param String" -> "@param string".
/// The types come from the groups "simple", "alias" and "meta", without the
/// excluded ones.
#[derive(Clone)]
pub struct PhpdocTypes {
    pub types: Vec<String>,
}

impl Default for PhpdocTypes {
    fn default() -> Self {
        PhpdocTypes {
            types: types_of(&["alias", "meta", "simple"]),
        }
    }
}

impl Fixer for PhpdocTypes {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTypesFixer.php")
    }

    fn priority(&self) -> i32 {
        16
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let strings = |key: &str| {
            let list = options.get(key)?.as_array()?;
            Some(list.iter().filter_map(Value::as_str).collect::<Vec<_>>())
        };
        let groups = strings("groups").unwrap_or_else(|| vec!["simple", "alias", "meta"]);
        let mut types = types_of(&groups);
        if let Some(exclude) = strings("exclude") {
            types.retain(|ty| !exclude.contains(&ty.as_str()));
        }
        Some(Box::new(PhpdocTypes { types }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        rename_types(s, |name| {
            let lower = name.to_ascii_lowercase();
            self.types
                .iter()
                .any(|ty| ty.as_bytes() == lower)
                .then_some(lower)
        })
    }
}

fn types_of(groups: &[&str]) -> Vec<String> {
    let mut types = Vec::new();
    for group in groups {
        let of_group: &[&str] = match *group {
            "alias" => ALIAS,
            "meta" => META,
            "simple" => SIMPLE,
            _ => &[],
        };
        types.extend(of_group.iter().map(|ty| ty.to_string()));
    }
    types
}

const ALIAS: &[&str] = &["boolean", "double", "integer"];

#[rustfmt::skip]
const META: &[&str] = &[
    "$this", "false", "mixed", "parent", "resource", "scalar", "self", "static", "true", "void",
];

#[rustfmt::skip]
const SIMPLE: &[&str] = &[
    "array", "bool", "callable", "float", "int", "iterable", "null", "object", "string",
];
