use std::rc::Rc;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_fixer::fix_file;
use crate::phpcs_names::{is_class_keyword, is_property};
use crate::slevomat_phpdoc::{Annotation, NodeId, ParsedDoc, doc_open_before, is_modifier};
use crate::stream::Stream;
use crate::token::Kind;

use super::slevomat_type_hints_shared::{
    Ctx, HintKind, Options, TypeHint, annotation_pointers, has_description, property_type_hint,
};

/// Adds the native property types that the "@var" annotations allow and
/// removes the "@var" annotations that say no more.
#[derive(Default)]
pub struct PropertyTypeHint {
    options: Options,
}

impl Fixer for PropertyTypeHint {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\PropertyTypeHintSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/PropertyTypeHintSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// A native type turns what the annotation allowed into a TypeError.
    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(PropertyTypeHint {
            options: Options::from_config(options),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut options = self.options.clone();
        if !options.native {
            (options.mixed, options.union) = (false, false);
            (options.intersection, options.standalone) = (false, false);
        }
        fix_file(s, |f| {
            let c = Ctx::new(
                f,
                options.clone(),
                "SlevomatCodingStandard.TypeHints.PropertyTypeHint",
            );
            for i in 0..f.len() {
                if is_modifier(f, i) {
                    property(&c, i);
                }
            }
        })
    }
}

/// The doc comment and its "@var".
type Found = (Rc<ParsedDoc>, Annotation);

fn property(c: &Ctx, modifier: usize) {
    let f = c.f;
    if f.is_keyword(f.prev_effective(modifier), b"as") {
        return;
    }
    if f.next_effective(modifier + 1)
        .is_some_and(|next| is_modifier(f, next))
    {
        return;
    }
    let mut v = None;
    for j in modifier + 1..f.len() {
        if f.kind(j) == Kind::Variable {
            v = Some(j);
            break;
        }
        if f.is_any_keyword(j, &[b"function", b"const"])
            || is_class_keyword(f, j) && !f.is(f.prev_effective(j), b"::")
        {
            return;
        }
    }
    let Some(v) = v else {
        return;
    };
    if !is_property(f, v) || c.is_suppressed(v, c.sniff) {
        return;
    }
    let mut found = None;
    let mut prefixed = 0;
    let open = doc_open_before(f, v);
    if let Some(open) = open {
        if c.has_inheritdoc(Some(open)) {
            return;
        }
        let p = c.d.parse(open);
        if let Some(p) = &p {
            if let Some(a) = c.d.annotations(open, "@var").into_iter().next() {
                found = Some((Rc::clone(p), a));
            }
            prefixed = c
                .d
                .annotations(open, "")
                .iter()
                .filter(|a| {
                    !a.is_invalid(&p.tree) && (a.name == "@psalm-var" || a.name == "@phpstan-var")
                })
                .count();
        }
    }
    let th = property_type_hint(f, &c.n, v);
    type_hint(c, v, th.as_ref(), found.as_ref(), prefixed);
    traversable(c, v, th.as_ref(), found.as_ref(), prefixed);
    useless(c, v, open, th.as_ref(), found.as_ref());
}

fn var_type(found: Option<&Found>) -> Option<(&ParsedDoc, NodeId)> {
    let (p, a) = found?;
    let v = p.tree.value(a.node);
    if p.tree.node(v).kind != "VarTagValueNode" {
        return None;
    }
    Some((p, p.tree.child(v, 0)?))
}

fn type_hint(c: &Ctx, v: usize, th: Option<&TypeHint>, found: Option<&Found>, prefixed: usize) {
    let f = c.f;
    let inherited = c.has_override(v);
    let any_name = c.name("MissingAnyTypeHint");
    let native_name = c.name("MissingNativeTypeHint");
    let any_suppressed = c.is_suppressed(v, &any_name);
    let native_suppressed = c.is_suppressed(v, &native_name);
    if th.is_some() {
        c.report_useless_suppress(v, any_suppressed, &any_name);
        c.report_useless_suppress(v, native_suppressed, &native_name);
        return;
    }
    let Some((p, t)) = var_type(found) else {
        if prefixed != 0 {
            c.report_useless_suppress(v, any_suppressed, &any_name);
        }
        return;
    };
    if !c.o.native {
        return;
    }
    let Some((hint, nullable)) =
        c.native_type_hint(HintKind::Property, v, &p.toks, &p.tree, t, false)
    else {
        c.report_useless_suppress(v, native_suppressed, &native_name);
        return;
    };
    if native_suppressed || inherited {
        return;
    }
    f.changeset(|| {
        f.add_before(v, format!("{hint} ").as_bytes());
        if nullable && f.is_any(f.next_effective(v + 1), &[b";", b","]) {
            f.add(v, b" = null");
        }
    });
}

fn traversable(c: &Ctx, v: usize, th: Option<&TypeHint>, found: Option<&Found>, prefixed: usize) {
    let name = c.name("MissingTraversableTypeHintSpecification");
    let suppressed = c.is_suppressed(v, &name);
    let t = var_type(found);
    let has = th.is_some_and(|th| {
        let hint = th.hint.strip_prefix('?').unwrap_or(&th.hint);
        c.is_traversable(&c.fq(v, hint))
    }) || t.is_some_and(|(p, t)| c.contains_traversable(v, &p.tree, t));
    let Some((p, t)) = t else {
        if has && prefixed != 0 {
            c.report_useless_suppress(v, suppressed, &name);
        }
        return;
    };
    if !has && !c.contains_traversable(v, &p.tree, t)
        || c.contains_items_specification(v, &p.tree, t, false)
    {
        c.report_useless_suppress(v, suppressed, &name);
    }
}

fn useless(c: &Ctx, v: usize, open: Option<usize>, th: Option<&TypeHint>, found: Option<&Found>) {
    let (Some((p, a)), Some(open)) = (found, open) else {
        return;
    };
    let f = c.f;
    let name = c.name("UselessAnnotation");
    let suppressed = c.is_suppressed(v, &name);
    if !c.is_annotation_useless(v, th, p, a) {
        c.report_useless_suppress(v, suppressed, &name);
        return;
    }
    if suppressed {
        return;
    }
    let only_vars =
        !has_description(f, open) && c.d.annotations(open, "").iter().all(|a| a.name == "@var");
    if only_vars {
        let Some(next) = f.next_effective(p.close + 1) else {
            return;
        };
        f.changeset(|| f.remove(open..next));
        return;
    }
    let (start, end) = annotation_pointers(f, p, a.node);
    let Some(star) = (0..start)
        .rev()
        .find(|&j| f.doc(j) == Some(crate::phpcs_file::DocPart::Star))
    else {
        return;
    };
    c.remove_annotation_line(star + 1, star, end + 1);
}
