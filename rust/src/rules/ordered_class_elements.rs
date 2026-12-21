use std::collections::HashMap;

use crate::class_elements::{Element, ElementKind, PHPUNIT_METHODS, Visibility, elements, reorder};
use crate::class_like::body_open;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

/// Orders class elements: traits, cases, constants, properties, then methods.
pub struct OrderedClassElements;

impl Fixer for OrderedClassElements {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\OrderedClassElementsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/OrderedClassElementsFixer.php")
    }

    fn priority(&self) -> i32 {
        65
    }

    /// "order": the element types in order; "sort_algorithm": "none" or
    /// "alpha" within a type; "case_sensitive": a bool for "alpha".
    fn with_config(&self, config: &Value) -> Option<Box<dyn Fixer>> {
        let order = match config.get("order") {
            Some(Value::Array(order)) => order.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        // like blink, no types is the default order
        let order = if order.is_empty() {
            DEFAULT_ORDER.to_vec()
        } else {
            order
        };
        let options = Options {
            positions: type_positions(&order),
            alpha: config.get("sort_algorithm").and_then(Value::as_str) == Some("alpha"),
            case_sensitive: config
                .get("case_sensitive")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        };
        with_options(OrderedClassElements, options, |o, s| {
            fix_classes(s, |s, elements| {
                let mut sorted: Vec<(usize, Vec<u8>, Element)> = elements
                    .iter()
                    .map(|e| {
                        let (position, name) = configured_position(o, s, e);
                        (position, name, e.clone())
                    })
                    .collect();
                sorted.sort_by(|a, b| {
                    a.0.cmp(&b.0).then_with(|| {
                        if o.alpha {
                            a.1.cmp(&b.1)
                        } else {
                            a.2.start.cmp(&b.2.start)
                        }
                    })
                });
                sorted.into_iter().map(|(_, _, e)| e).collect()
            })
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_classes(s, |_, elements| {
            let mut sorted = elements.to_vec();
            sorted.sort_by_key(position);
            sorted
        })
    }
}

fn fix_classes(s: &mut Stream, sort: impl Fn(&Stream, &[Element]) -> Vec<Element>) -> bool {
    let mut changed = false;
    let mut i = 0;
    while i < s.len() {
        let is_enum_name = s.is_keyword(Some(i), b"enum")
            && s.next_meaningful(i)
                .is_none_or(|n| s.kind(n) != Kind::Ident);
        if s.is_class_like(i)
            && !is_enum_name
            && let Some(open) = body_open(s, i)
        {
            let elements = elements(s, open);
            let sorted = sort(s, &elements);
            changed |= reorder(s, open, &elements, &sorted);
            i = elements.last().map_or(open, |last| last.end);
        }
        i += 1;
    }
    changed
}

fn position(element: &Element) -> usize {
    let visibility = element.visibility as usize;
    match element.kind {
        ElementKind::TraitImport => 0,
        ElementKind::Case => 10,
        ElementKind::Const => 20 + 10 * visibility,
        ElementKind::Property => 50 + 10 * visibility,
        ElementKind::Construct => 80,
        ElementKind::Destruct => 90,
        ElementKind::Magic => 100,
        ElementKind::PhpUnit => {
            let name = element.name.to_ascii_lowercase();
            let order = PHPUNIT_METHODS.iter().position(|method| *method == name);
            111 + order.unwrap_or(0)
        }
        ElementKind::Method => 120 + 10 * visibility,
    }
}

const DEFAULT_ORDER: &[&str] = &[
    "use_trait",
    "case",
    "constant_public",
    "constant_protected",
    "constant_private",
    "property_public",
    "property_protected",
    "property_private",
    "construct",
    "destruct",
    "magic",
    "phpunit",
    "method_public",
    "method_protected",
    "method_private",
];

/// TYPE_HIERARCHY: a type not in the order takes the place of its first
/// parent there.
const TYPE_HIERARCHY: &[(&str, &[&str])] = &[
    ("use_trait", &[]),
    ("public", &[]),
    ("protected", &[]),
    ("private", &[]),
    ("case", &["public"]),
    ("constant", &[]),
    ("constant_public", &["constant", "public"]),
    ("constant_protected", &["constant", "protected"]),
    ("constant_private", &["constant", "private"]),
    ("property", &[]),
    ("property_static", &["property"]),
    ("property_public", &["property", "public"]),
    ("property_protected", &["property", "protected"]),
    ("property_private", &["property", "private"]),
    (
        "property_public_abstract",
        &["property_abstract", "property_public"],
    ),
    (
        "property_public_readonly",
        &["property_readonly", "property_public"],
    ),
    (
        "property_protected_abstract",
        &["property_abstract", "property_protected"],
    ),
    (
        "property_protected_readonly",
        &["property_readonly", "property_protected"],
    ),
    (
        "property_private_readonly",
        &["property_readonly", "property_private"],
    ),
    (
        "property_public_static",
        &["property_static", "property_public"],
    ),
    (
        "property_protected_static",
        &["property_static", "property_protected"],
    ),
    (
        "property_private_static",
        &["property_static", "property_private"],
    ),
    ("method", &[]),
    ("method_abstract", &["method"]),
    ("method_static", &["method"]),
    ("method_public", &["method", "public"]),
    ("method_protected", &["method", "protected"]),
    ("method_private", &["method", "private"]),
    (
        "method_public_abstract",
        &["method_abstract", "method_public"],
    ),
    (
        "method_protected_abstract",
        &["method_abstract", "method_protected"],
    ),
    (
        "method_private_abstract",
        &["method_abstract", "method_private"],
    ),
    (
        "method_public_abstract_static",
        &["method_abstract", "method_static", "method_public"],
    ),
    (
        "method_protected_abstract_static",
        &["method_abstract", "method_static", "method_protected"],
    ),
    (
        "method_private_abstract_static",
        &["method_abstract", "method_static", "method_private"],
    ),
    ("method_public_static", &["method_static", "method_public"]),
    (
        "method_protected_static",
        &["method_static", "method_protected"],
    ),
    (
        "method_private_static",
        &["method_static", "method_private"],
    ),
];

struct Options {
    positions: HashMap<String, usize>,
    alpha: bool,
    case_sensitive: bool,
}

/// configurePostNormalisation: the place of each type, times 10 so that the
/// last digit orders the PHPUnit methods.
fn type_positions(order: &[&str]) -> HashMap<String, usize> {
    let mut positions: HashMap<String, usize> = HashMap::new();
    for (i, name) in order.iter().enumerate() {
        positions.insert((*name).to_owned(), i);
    }
    let mut unset: Vec<&str> = Vec::new();
    for (name, parents) in TYPE_HIERARCHY {
        if positions.contains_key(*name) {
            continue;
        }
        let parent = parents
            .iter()
            .find_map(|p| positions.get(*p).filter(|_| !unset.contains(p)).copied());
        positions.insert((*name).to_owned(), parent.unwrap_or(0));
        if parent.is_none() {
            unset.push(name);
        }
    }
    for (name, position) in &mut positions {
        if unset.contains(&name.as_str()) {
            *position = order.len();
        }
        *position *= 10;
    }
    positions
}

/// getTypePosition, and the name that "alpha" sorts by.
fn configured_position(o: &Options, s: &Stream, e: &Element) -> (usize, Vec<u8>) {
    let (is_abstract, is_static, is_readonly, at) = modifiers(s, e);
    let next = s
        .next_meaningful(at)
        .map(|n| s.at(n).value.to_vec())
        .unwrap_or_default();
    let name = match e.kind {
        ElementKind::PhpUnit => next.to_ascii_lowercase(),
        ElementKind::Property => s.at(at).value.to_vec(),
        ElementKind::Const => s
            .next_punct(at, &[b"="])
            .and_then(|eq| s.prev_meaningful(eq))
            .map(|n| s.at(n).value.to_vec())
            .unwrap_or_default(),
        _ => next,
    };
    let sort_name = if o.case_sensitive {
        name.clone()
    } else {
        String::from_utf8_lossy(&name).to_lowercase().into_bytes()
    };
    let is_method = matches!(
        e.kind,
        ElementKind::Method | ElementKind::Magic | ElementKind::PhpUnit
    );
    if is_method
        && let Some(&p) = o
            .positions
            .get(&format!("method:{}", String::from_utf8_lossy(&name)))
    {
        return (p, sort_name);
    }
    let special = match e.kind {
        ElementKind::Construct => Some("construct"),
        ElementKind::Destruct => Some("destruct"),
        ElementKind::Magic => Some("magic"),
        ElementKind::PhpUnit => Some("phpunit"),
        _ => None,
    };
    if let Some(&p) = special.and_then(|t| o.positions.get(t)) {
        let phpunit = PHPUNIT_METHODS
            .iter()
            .position(|m| *m == name.as_slice())
            .filter(|_| e.kind == ElementKind::PhpUnit)
            .map_or(0, |i| i + 1);
        return (p + phpunit, sort_name);
    }
    let kind = match e.kind {
        ElementKind::TraitImport => return (o.positions["use_trait"], sort_name),
        ElementKind::Case => return (o.positions["case"], sort_name),
        ElementKind::Const => "constant",
        ElementKind::Property => "property",
        _ => "method",
    };
    let visibility = match e.visibility {
        Visibility::Public => "public",
        Visibility::Protected => "protected",
        Visibility::Private => "private",
    };
    let mut name_of_type = format!("{kind}_{visibility}");
    for (has, suffix) in [
        (is_abstract, "_abstract"),
        (is_static, "_static"),
        (is_readonly, "_readonly"),
    ] {
        if has {
            name_of_type.push_str(suffix);
        }
    }
    (
        o.positions.get(&name_of_type).copied().unwrap_or(0),
        sort_name,
    )
}

/// Whether the element is abstract, static and readonly, and the index of
/// its keyword or variable.
fn modifiers(s: &Stream, e: &Element) -> (bool, bool, bool, usize) {
    let (mut is_abstract, mut is_static, mut is_readonly) = (false, false, false);
    let mut i = e.start;
    while i <= e.end {
        let at = Some(i);
        if s.kind(i) == Kind::AttributeStart {
            i = s.attribute_end(i).unwrap_or(i) + 1;
            continue;
        }
        if s.kind(i) == Kind::Variable
            || s.is_any_keyword(at, &[b"use", b"case", b"const", b"function"])
        {
            break;
        }
        is_abstract |= s.is_keyword(at, b"abstract");
        is_static |= s.is_keyword(at, b"static");
        is_readonly |= s.is_keyword(at, b"readonly");
        i += 1;
    }
    (is_abstract, is_static, is_readonly, i)
}
