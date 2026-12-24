use std::rc::Rc;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_fixer::fix_file;
use crate::phpcs_names::function_paren;
use crate::slevomat_phpdoc::{Annotation, NodeId, ParsedDoc, doc_open_before};
use crate::stream::Stream;

use super::slevomat_type_hints_shared::{
    Ctx, HintKind, Options, TypeHint, annotation_pointers, function_name, return_type_hint,
};

/// Adds the native return types that the "@return" annotations allow, "void"
/// to functions that return nothing, and removes the "@return" annotations
/// that say no more.
#[derive(Default)]
pub struct ReturnTypeHint {
    options: Options,
}

impl Fixer for ReturnTypeHint {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\ReturnTypeHintSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/ReturnTypeHintSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// A native type turns what the annotation allowed into a TypeError.
    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(ReturnTypeHint {
            options: Options::from_config(options),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            let c = Ctx::new(
                f,
                self.options.clone(),
                "SlevomatCodingStandard.TypeHints.ReturnTypeHint",
            );
            for function in 0..f.len() {
                if !f.is_keyword(function, b"function")
                    || function_paren(f, function).is_none()
                    || c.is_suppressed(function, c.sniff)
                {
                    continue;
                }
                if f.is_closure(function) {
                    closure_return_type_hint(&c, function);
                    continue;
                }
                let th = return_type_hint(f, function);
                let (p, returns) = c.annotations(function, "@return");
                let annotation = returns.into_iter().next();
                let (_, all) = c.annotations(function, "");
                let prefixed = p.as_ref().map_or(0, |p| {
                    all.iter()
                        .filter(|a| {
                            !a.is_invalid(&p.tree)
                                && (a.name == "@psalm-return" || a.name == "@phpstan-return")
                        })
                        .count()
                });
                let found = p.zip(annotation);
                type_hint(&c, function, th.as_ref(), found.as_ref(), prefixed);
                traversable(&c, function, th.as_ref(), found.as_ref(), prefixed);
                useless(&c, function, th.as_ref(), found.as_ref());
            }
        })
    }
}

/// The doc comment and its "@return".
type Found = (Rc<ParsedDoc>, Annotation);

fn return_type(found: Option<&Found>) -> Option<(&ParsedDoc, NodeId)> {
    let (p, a) = found?;
    if a.is_invalid(&p.tree) {
        return None;
    }
    Some((p, p.tree.child(p.tree.value(a.node), 0)?))
}

fn is_never(t: &str) -> bool {
    matches!(t, "never" | "never-return" | "never-returns" | "no-return")
}

fn type_hint(
    c: &Ctx,
    function: usize,
    th: Option<&TypeHint>,
    found: Option<&Found>,
    prefixed: usize,
) {
    let f = c.f;
    let inherited = c.has_override(function) || c.has_inheritdoc(doc_open_before(f, function));
    let any_name = c.name("MissingAnyTypeHint");
    let native_name = c.name("MissingNativeTypeHint");
    let any_suppressed = c.is_suppressed(function, &any_name);
    let native_suppressed = c.is_suppressed(function, &native_name);
    let t = return_type(found);
    let has_annotation = t.is_some();
    let identifier = t
        .map(|(p, t)| p.tree.node(t))
        .filter(|n| n.kind == "IdentifierTypeNode")
        .map(|n| n.name.to_ascii_lowercase());
    let never = identifier.as_deref().is_some_and(is_never);
    if let Some(th) = th {
        c.report_useless_suppress(function, any_suppressed, &any_name);
        c.report_useless_suppress(function, native_suppressed, &native_name);
        if c.o.never && th.hint == "void" && never {
            f.changeset(|| f.replace_tabs(th.start, b"never"));
        }
        if c.o.standalone
            && th.hint == "bool"
            && let Some(lc) = identifier
                .as_deref()
                .filter(|lc| matches!(*lc, "true" | "false"))
        {
            f.changeset(|| f.replace_tabs(th.start, lc.as_bytes()));
        }
        return;
    }
    if matches!(
        function_name(f, function).as_slice(),
        b"__construct" | b"__destruct" | b"__clone"
    ) {
        c.report_useless_suppress(function, any_suppressed, &any_name);
        c.report_useless_suppress(function, native_suppressed, &native_name);
        return;
    }
    let void_or_never = identifier.as_deref() == Some("void") || never;
    let is_abstract = f.scope_closer(function).is_none();
    let returns_value = if is_abstract {
        has_annotation && !void_or_never
    } else {
        c.returns_value(function)
    };
    let Some(close) = function_paren(f, function).and_then(|open| f.closer(open)) else {
        return;
    };
    if (returns_value || is_abstract) && !has_annotation {
        if prefixed != 0 {
            c.report_useless_suppress(function, any_suppressed, &any_name);
        }
        return;
    }
    if !returns_value && (!has_annotation || void_or_never) {
        if !native_suppressed && !inherited {
            let fixed = if c.o.never && never { "never" } else { "void" };
            f.changeset(|| f.add(close, format!(": {fixed}").as_bytes()));
        }
        return;
    }
    if returns_value && void_or_never {
        return;
    }
    let Some((p, t)) = t else {
        return;
    };
    let Some((hint, _)) =
        c.native_type_hint(HintKind::Return, function, &p.toks, &p.tree, t, false)
    else {
        c.report_useless_suppress(function, native_suppressed, &native_name);
        return;
    };
    if native_suppressed || inherited {
        return;
    }
    f.changeset(|| f.add(close, format!(": {hint}").as_bytes()));
}

fn traversable(
    c: &Ctx,
    function: usize,
    th: Option<&TypeHint>,
    found: Option<&Found>,
    prefixed: usize,
) {
    let name = c.name("MissingTraversableTypeHintSpecification");
    let suppressed = c.is_suppressed(function, &name);
    let t = return_type(found);
    let has = th.is_some_and(|th| {
        let hint = th.hint.strip_prefix('?').unwrap_or(&th.hint);
        c.is_traversable(&c.fq(function, hint))
    }) || t.is_some_and(|(p, t)| c.contains_traversable(function, &p.tree, t));
    let Some((p, t)) = t else {
        if has && prefixed != 0 {
            c.report_useless_suppress(function, suppressed, &name);
        }
        return;
    };
    if !has && !c.contains_traversable(function, &p.tree, t)
        || c.contains_items_specification(function, &p.tree, t, false)
    {
        c.report_useless_suppress(function, suppressed, &name);
    }
}

fn useless(c: &Ctx, function: usize, th: Option<&TypeHint>, found: Option<&Found>) {
    let Some((p, a)) = found else {
        return;
    };
    let f = c.f;
    let name = c.name("UselessAnnotation");
    let suppressed = c.is_suppressed(function, &name);
    if !c.is_annotation_useless(function, th, p, a) {
        c.report_useless_suppress(function, suppressed, &name);
        return;
    }
    if suppressed {
        return;
    }
    let (start, end) = annotation_pointers(f, p, a.node);
    c.remove_annotation_line(start, p.open, end + 1);
}

fn closure_return_type_hint(c: &Ctx, function: usize) {
    let f = c.f;
    if return_type_hint(f, function).is_some() || c.returns_value(function) {
        return;
    }
    let Some(close) = f.scope_closer(function) else {
        return;
    };
    let Some(position) = f.partner(close).and_then(|open| f.prev_effective(open)) else {
        return;
    };
    if position < function {
        return;
    }
    f.changeset(|| f.add(position, b": void"));
}
