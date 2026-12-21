use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::{Names, content};
use crate::slevomat_phpdoc::{
    Docs, Field, NodeId, ParsedDoc, clone_node, is_doc_open, nodes_by_type,
};
use crate::stream::Stream;
use crate::token::Kind;

use super::slevomat_type_hint_format::{
    Format, FormatHint, bool_option, each_type_hint, fix_type_hint, is_function_token, is_variable,
    is_ws, nullability, space_after_open, space_around, space_before_close, space_operators,
    string_option,
};
use super::slevomat_type_hints_shared::{print_type, raw};

/// Formats the spaces, the short nullable and the null position of native
/// union, intersection and DNF type hints, and optionally of doc comment types.
#[derive(Clone, Default)]
pub struct DNFTypeHintFormat {
    disable: bool,
    doc_comments: bool,
    around_operators: String,
    in_parentheses: String,
    format: Format,
}

impl Fixer for DNFTypeHintFormat {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\DNFTypeHintFormatSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/DNFTypeHintFormatSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(DNFTypeHintFormat {
            disable: !bool_option(options, "enable", true),
            doc_comments: bool_option(options, "enableForDocComments", false),
            around_operators: string_option(options, "withSpacesAroundOperators"),
            in_parentheses: string_option(options, "withSpacesInsideParentheses"),
            format: Format::from_config(options),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        // without options the sniff changes nothing
        let nothing_set = self.around_operators.is_empty()
            && self.in_parentheses.is_empty()
            && self.format.short_nullable.is_empty()
            && self.format.null_position.is_empty();
        if self.disable || nothing_set {
            return false;
        }
        fix_file(s, |f| {
            let n = Names::new(f);
            let d = Docs::new(f);
            for i in 0..f.len() {
                if is_doc_open(f, i) {
                    if self.doc_comments {
                        self.process_doc_comment(f, &d, i);
                    }
                    continue;
                }
                if is_variable(f, i) || is_function_token(f, i) {
                    each_type_hint(f, &n, i, |t| self.check(f, &n, t));
                }
            }
        })
    }
}

impl DNFTypeHintFormat {
    fn check(&self, f: &PhpcsFixer, n: &Names, t: &FormatHint) {
        let count = t.hint.matches(['|', '&']).count() + 1;
        if count > 1 {
            let original = content(f, t.start, t.end);
            let is_operator = |i: usize| n.is_type_operator(i) && f.is_any(i, &[b"|", b"&"]);
            let is_space = |i: usize| f.kind(i) == Kind::Whitespace;
            let around = |i: usize, test: &dyn Fn(usize) -> bool| {
                (i > 0 && test(i - 1)) || (i + 1 < f.len() && test(i + 1))
            };
            let unspaced_operator =
                |i: usize| is_operator(i) && (f.content(i - 1) != b" " || f.content(i + 1) != b" ");
            match self.around_operators.as_str() {
                "no" if (t.start..t.end).any(|i| is_space(i) && around(i, &is_operator)) => {
                    fix_type_hint(f, t, &space_operators(&original, false));
                }
                "yes" if (t.start..t.end).any(unspaced_operator) => {
                    fix_type_hint(f, t, &space_operators(&original, true));
                }
                _ => {}
            }
            let is_open = |i: usize| n.is_type_operator(i) && f.is(i, b"(");
            let is_close = |i: usize| n.is_type_operator(i) && f.is(i, b")");
            let spaced = |i: usize| is_space(i) && ((i > 0 && is_open(i - 1)) || is_close(i + 1));
            let unspaced = |i: usize| {
                (is_open(i) && f.content(i + 1) != b" ")
                    || (is_close(i) && f.content(i - 1) != b" ")
            };
            match self.in_parentheses.as_str() {
                "no" if (t.start..t.end).any(spaced) => {
                    let fixed = space_after_open(&original, false, false);
                    fix_type_hint(f, t, &space_before_close(&fixed, false, false));
                }
                "yes" if (t.start..=t.end).any(unspaced) => {
                    let fixed = space_after_open(&original, true, true);
                    fix_type_hint(f, t, &space_before_close(&fixed, true, true));
                }
                _ => {}
            }
        }
        if t.hint.contains('&') {
            return;
        }
        nullability(f, n, t, &self.format, count);
    }

    fn process_doc_comment(&self, f: &PhpcsFixer, d: &Docs, open: usize) {
        let Some(p) = d.parse(open) else {
            return;
        };
        let tree = &p.tree;
        let is_null = |t: NodeId| {
            tree.node(t).kind == "IdentifierTypeNode" && tree.node(t).name.to_lowercase() == "null"
        };
        for a in &p.annotations {
            if a.is_invalid(tree) {
                continue;
            }
            if !self.around_operators.is_empty() {
                for u in nodes_by_type(tree, a.node, "UnionTypeNode") {
                    self.doc_operator_spacing(f, &p, u, b'|');
                }
                for u in nodes_by_type(tree, a.node, "IntersectionTypeNode") {
                    self.doc_operator_spacing(f, &p, u, b'&');
                }
            }
            if !self.in_parentheses.is_empty() {
                for u in nodes_by_type(tree, a.node, "UnionTypeNode") {
                    for &t in tree.list(u, 0) {
                        if tree.node(t).kind == "IntersectionTypeNode" {
                            self.doc_parentheses_spacing(f, &p, t);
                        }
                    }
                }
            }
            if !self.format.null_position.is_empty() {
                for u in nodes_by_type(tree, a.node, "UnionTypeNode") {
                    self.doc_null_position(f, d, &p, u);
                }
            }
            match self.format.short_nullable.as_str() {
                "no" => {
                    for t in nodes_by_type(tree, a.node, "NullableTypeNode") {
                        let raw = raw(&p.toks, tree, t);
                        let inner = tree
                            .child(t, 0)
                            .map(|c| print_type(&p.toks, tree, c))
                            .unwrap_or_default();
                        let sep = if self.around_operators == "yes" {
                            " | "
                        } else {
                            "|"
                        };
                        let fixed = if self.format.null_position == "first" {
                            format!("null{sep}{inner}")
                        } else {
                            format!("{inner}{sep}null")
                        };
                        fix_doc_text(f, &p, &raw, &fixed);
                    }
                }
                "yes" => {
                    for u in nodes_by_type(tree, a.node, "UnionTypeNode") {
                        let types = tree.list(u, 0);
                        if types.len() != 2 {
                            continue;
                        }
                        let mut null = None;
                        let mut other = None;
                        for &t in types {
                            if is_null(t) {
                                null = Some(t);
                            } else {
                                other = Some(t);
                            }
                        }
                        let (Some(_), Some(other)) = (null, other) else {
                            continue;
                        };
                        if tree.node(other).kind == "IntersectionTypeNode" {
                            continue;
                        }
                        let fixed = format!("?{}", print_type(&p.toks, tree, other));
                        fix_doc_text(f, &p, &raw(&p.toks, tree, u), &fixed);
                    }
                }
                _ => {}
            }
        }
    }

    fn doc_operator_spacing(&self, f: &PhpcsFixer, p: &ParsedDoc, t: NodeId, operator: u8) {
        let raw = raw(&p.toks, &p.tree, t);
        let v = raw.as_bytes();
        let fixed = match self.around_operators.as_str() {
            "no" => {
                let spaced = v.iter().enumerate().any(|(i, &c)| {
                    c == operator
                        && ((i > 0 && is_ws(v[i - 1])) || v.get(i + 1).is_some_and(|&c| is_ws(c)))
                });
                if !spaced {
                    return;
                }
                space_around(v, |c| c == operator, false)
            }
            "yes" => {
                if !missing_space_around(v, operator) {
                    return;
                }
                space_around(v, |c| c == operator, true)
            }
            _ => return,
        };
        fix_doc_text(f, p, &raw, &String::from_utf8_lossy(&fixed));
    }

    fn doc_parentheses_spacing(&self, f: &PhpcsFixer, p: &ParsedDoc, t: NodeId) {
        let raw = raw(&p.toks, &p.tree, t);
        let v = raw.as_bytes();
        let fixed = match self.in_parentheses.as_str() {
            "no" => {
                // ^\(\s|\s\)$
                let spaced = (v.len() > 1 && v[0] == b'(' && is_ws(v[1]))
                    || (v.len() > 1 && v[v.len() - 1] == b')' && is_ws(v[v.len() - 2]));
                if !spaced {
                    return;
                }
                space_before_close(&space_after_open(v, false, false), false, false)
            }
            "yes" => {
                // ^\([^ ]|[^ ]\)$
                let unspaced = (v.len() > 1 && v[0] == b'(' && v[1] != b' ')
                    || (v.len() > 1 && v[v.len() - 1] == b')' && v[v.len() - 2] != b' ');
                if !unspaced {
                    return;
                }
                // ^\(\s* and \s*\)$
                let mut fixed = v.to_vec();
                if fixed.first() == Some(&b'(') {
                    let run = fixed[1..].iter().take_while(|&&c| is_ws(c)).count();
                    fixed.splice(..1 + run, *b"( ");
                }
                if fixed.last() == Some(&b')') {
                    let end = fixed.len() - 1;
                    let run = fixed[..end].iter().rev().take_while(|&&c| is_ws(c)).count();
                    fixed.splice(end - run.., *b" )");
                }
                fixed
            }
            _ => return,
        };
        fix_doc_text(f, p, &raw, &String::from_utf8_lossy(&fixed));
    }

    fn doc_null_position(&self, f: &PhpcsFixer, d: &Docs, p: &ParsedDoc, u: NodeId) {
        let tree = &p.tree;
        let types = tree.list(u, 0).to_vec();
        let Some(at) = types.iter().position(|&t| {
            tree.node(t).kind == "IdentifierTypeNode" && tree.node(t).name.to_lowercase() == "null"
        }) else {
            return;
        };
        let first = self.format.null_position == "first";
        if (!first && self.format.null_position == "last" && at == types.len() - 1)
            || (first && at == 0)
        {
            return;
        }
        let mut reordered: Vec<NodeId> = types
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != at)
            .map(|(_, &t)| t)
            .collect();
        if first {
            reordered.insert(0, types[at]);
        } else {
            reordered.push(types[at]);
        }
        let mut tree = p.tree.clone();
        let fixed = clone_node(&mut tree, u);
        tree.node_mut(fixed).fields[0] = Field::List(reordered);
        d.fix_node(f, p.open, tree, u, fixed);
    }
}

/// preg_match('~(?<! )OP|OP(?! )~').
fn missing_space_around(raw: &[u8], operator: u8) -> bool {
    raw.iter().enumerate().any(|(i, &c)| {
        c == operator && (i == 0 || raw[i - 1] != b' ' || i + 1 >= raw.len() || raw[i + 1] != b' ')
    })
}

/// fixDocCommentTypeText.
fn fix_doc_text(f: &PhpcsFixer, p: &ParsedDoc, original: &str, fixed: &str) {
    let doc = content(f as &PhpcsFile, p.open, p.close);
    let replaced = replace_all(&doc, original.as_bytes(), fixed.as_bytes());
    f.changeset(|| f.change(p.open, p.close, &replaced));
}

/// Go's strings.ReplaceAll.
fn replace_all(v: &[u8], old: &[u8], new: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    if old.is_empty() {
        let text = String::from_utf8_lossy(v);
        out.extend_from_slice(new);
        for c in text.chars() {
            out.extend_from_slice(c.to_string().as_bytes());
            out.extend_from_slice(new);
        }
        return out;
    }
    let mut i = 0;
    while i < v.len() {
        if v[i..].starts_with(old) {
            out.extend_from_slice(new);
            i += old.len();
        } else {
            out.push(v[i]);
            i += 1;
        }
    }
    out
}
