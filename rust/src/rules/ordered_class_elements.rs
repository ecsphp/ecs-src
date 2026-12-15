use crate::class_elements::{Element, ElementKind, PHPUNIT_METHODS, elements, reorder};
use crate::class_like::body_open;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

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

    fn fix(&self, s: &mut Stream) -> bool {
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
                let mut sorted = elements.clone();
                sorted.sort_by_key(position);
                changed |= reorder(s, open, &elements, &sorted);
                i = elements.last().map_or(open, |last| last.end);
            }
            i += 1;
        }
        changed
    }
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
