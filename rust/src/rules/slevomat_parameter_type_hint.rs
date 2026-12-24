use std::collections::HashMap;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_fixer::fix_file;
use crate::phpcs_names::function_paren;
use crate::slevomat_phpdoc::doc_open_before;
use crate::stream::Stream;

use super::slevomat_type_hints_shared::{
    Ctx, HintKind, Options, Param, ParamAnnotation, annotation_pointers, function_name,
};

/// Adds the native parameter types that the "@param" annotations allow and
/// removes the "@param" annotations that say no more.
#[derive(Default)]
pub struct ParameterTypeHint {
    options: Options,
}

impl Fixer for ParameterTypeHint {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\ParameterTypeHintSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/ParameterTypeHintSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// A native type turns what the annotation allowed into a TypeError.
    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(ParameterTypeHint {
            options: Options::from_config(options),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            let c = Ctx::new(
                f,
                self.options.clone(),
                "SlevomatCodingStandard.TypeHints.ParameterTypeHint",
            );
            for function in 0..f.len() {
                if !f.is_named_function(function)
                    || function_paren(f, function).is_none()
                    || c.is_suppressed(function, c.sniff)
                {
                    continue;
                }
                let params = c.parameters(function);
                let annotations = c.parameter_annotations(function, &[]);
                let prefixed = c.parameter_annotations(function, &["psalm-", "phpstan-"]);
                type_hints(&c, function, &params, &annotations, &prefixed);
                traversable(&c, function, &params, &annotations, &prefixed);
                useless(&c, function, &params, &annotations);
            }
        })
    }
}

type Annotations = HashMap<Vec<u8>, ParamAnnotation>;

fn type_hints(
    c: &Ctx,
    function: usize,
    params: &[Param],
    annotations: &Annotations,
    prefixed: &Annotations,
) {
    let f = c.f;
    let inherited = c.has_override(function) || c.has_inheritdoc(doc_open_before(f, function));
    let any_name = c.name("MissingAnyTypeHint");
    let native_name = c.name("MissingNativeTypeHint");
    let any_suppressed = c.is_suppressed(function, &any_name);
    let native_suppressed = c.is_suppressed(function, &native_name);
    let mut suppressed_errors = 0;
    let constructor =
        f.is_method(function) && function_name(f, function).eq_ignore_ascii_case(b"__construct");
    let Some(open) = function_paren(f, function) else {
        return;
    };
    for param in params {
        if param.hint.is_some() {
            continue;
        }
        let mut promoted = false;
        if constructor && let Some(pointer) = c.parameter_pointer(function, &param.name) {
            let before = (0..pointer)
                .rev()
                .find(|&j| f.is(j, b",") || (f.is(j, b"(") && !c.n.is_type_operator(j)));
            let v = f.next_effective(before.map_or(0, |b| b + 1));
            promoted = f.is_any_keyword(v, &[b"public", b"protected", b"private"]);
        }
        let pa = annotations.get(&param.name);
        let Some(pa) = pa.filter(|pa| {
            pa.p.tree.node(pa.p.tree.value(pa.a.node)).kind != "TypelessParamTagValueNode"
        }) else {
            if prefixed.contains_key(&param.name) {
                continue;
            }
            if any_suppressed {
                suppressed_errors += 1;
            }
            continue;
        };
        let tree = &pa.p.tree;
        let v = tree.value(pa.a.node);
        if tree.node(v).kind == "InvalidTagValueNode" {
            continue;
        }
        let Some(t) = tree.child(v, 0) else {
            continue;
        };
        let tn = tree.node(t);
        if tn.kind == "IdentifierTypeNode"
            && tn.name.eq_ignore_ascii_case("null")
            && !c.o.standalone
        {
            continue;
        }
        let Some((hint, _)) =
            c.native_type_hint(HintKind::Parameter, function, &pa.p.toks, tree, t, promoted)
        else {
            continue;
        };
        if native_suppressed {
            suppressed_errors += 1;
            continue;
        }
        if inherited {
            continue;
        }
        let Some(pointer) = c.parameter_pointer(function, &param.name) else {
            continue;
        };
        let mut before = pointer;
        while let Some(prev) = f.prev_effective(before) {
            if prev <= open || !f.is_any(prev, &[b"&", b"..."]) {
                break;
            }
            before = prev;
        }
        f.changeset(|| f.add_before(before, format!("{hint} ").as_bytes()));
    }
    if suppressed_errors > 0 {
        return;
    }
    c.report_useless_suppress(function, any_suppressed, &any_name);
    c.report_useless_suppress(function, native_suppressed, &native_name);
}

fn traversable(
    c: &Ctx,
    function: usize,
    params: &[Param],
    annotations: &Annotations,
    prefixed: &Annotations,
) {
    let name = c.name("MissingTraversableTypeHintSpecification");
    let suppressed = c.is_suppressed(function, &name);
    let mut is_useless = true;
    for param in params {
        if prefixed.contains_key(&param.name) {
            continue;
        }
        let pa = annotations.get(&param.name);
        let typed = pa.filter(|pa| {
            let kind = pa.p.tree.node(pa.p.tree.value(pa.a.node)).kind;
            kind != "TypelessParamTagValueNode" && kind != "InvalidTagValueNode"
        });
        let typed = typed.and_then(|pa| {
            let t = pa.p.tree.child(pa.p.tree.value(pa.a.node), 0)?;
            Some((pa, t))
        });
        let has = param
            .hint
            .as_ref()
            .is_some_and(|h| c.is_traversable(&c.fq(function, &h.hint)))
            || typed.is_some_and(|(pa, t)| c.contains_traversable(function, &pa.p.tree, t));
        if has && pa.is_none() {
            is_useless = false;
            continue;
        }
        let Some((pa, t)) = typed else {
            continue;
        };
        let tree = &pa.p.tree;
        if !has && !c.contains_traversable(function, tree, t)
            || c.contains_items_specification(function, tree, t, false)
        {
            continue;
        }
        is_useless = false;
    }
    if is_useless {
        c.report_useless_suppress(function, suppressed, &name);
    }
}

fn useless(c: &Ctx, function: usize, params: &[Param], annotations: &Annotations) {
    let f = c.f;
    let name = c.name("UselessAnnotation");
    let suppressed = c.is_suppressed(function, &name);
    let mut is_useless = true;
    for param in params {
        let Some(pa) = annotations.get(&param.name) else {
            continue;
        };
        if pa.p.tree.node(pa.p.tree.value(pa.a.node)).kind == "TypelessParamTagValueNode" {
            continue;
        }
        if !c.is_annotation_useless(function, param.hint.as_ref(), &pa.p, &pa.a) {
            continue;
        }
        is_useless = false;
        if suppressed {
            continue;
        }
        let (start, end) = annotation_pointers(f, &pa.p, pa.a.node);
        c.remove_annotation_line(start, pa.p.open, end);
    }
    if is_useless {
        c.report_useless_suppress(function, suppressed, &name);
    }
}
