//! The format preserving printer of phpstan/phpdoc-parser, as AnnotationHelper
//! and AnnotationTypeHelper use it.

use super::{
    Field, NEGATED, NodeId, OPTIONAL, REFERENCE, TokType, Token, Tree, UNSEALED, VARIADIC,
};

/// A LogicException of the printer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrintError;

type Res<T> = Result<T, PrintError>;

fn req(id: Option<NodeId>) -> Res<NodeId> {
    id.ok_or(PrintError)
}

/// PhpDocParserHelper::cloneNode: a deep copy whose every node has the node it
/// copies as its original.
pub fn clone_node(tree: &mut Tree, id: NodeId) -> NodeId {
    let mut c = tree.node(id).clone();
    c.orig = Some(id);
    let fields = std::mem::take(&mut c.fields);
    c.fields = fields
        .into_iter()
        .map(|f| match f {
            Field::Node(n) => Field::Node(n.map(|n| clone_node(tree, n))),
            Field::List(l) => Field::List(l.into_iter().map(|n| clone_node(tree, n)).collect()),
        })
        .collect();
    tree.nodes.push(c);
    tree.nodes.len() - 1
}

/// Swaps, below the clone n, the clone of target for fixed, like the visitor of
/// AnnotationHelper::changeAnnotationNode.
pub fn replace_in(
    tree: &mut Tree,
    n: NodeId,
    target: NodeId,
    fixed: NodeId,
) -> Result<(), PrintError> {
    let typed = typed_slot(tree.node(n).kind);
    let first = tree.child(n, 0);
    let fixed_kind = tree.node(fixed).kind;
    let swap = |tree: &mut Tree, c: NodeId| -> Res<NodeId> {
        if tree.node(c).orig == Some(target) {
            if let Some(want) = typed
                && Some(c) == first
                && fixed_kind != want
            {
                // a TypeError of the typed property in PHP
                return Err(PrintError);
            }
            return Ok(fixed);
        }
        replace_in(tree, c, target, fixed)?;
        Ok(c)
    };
    let fields = tree.node(n).fields.clone();
    let mut out = Vec::with_capacity(fields.len());
    for f in fields {
        out.push(match f {
            Field::Node(Some(c)) => Field::Node(Some(swap(tree, c)?)),
            Field::Node(None) => Field::Node(None),
            Field::List(l) => {
                let mut list = Vec::with_capacity(l.len());
                for c in l {
                    list.push(swap(tree, c)?);
                }
                Field::List(list)
            }
        });
    }
    tree.node_mut(n).fields = out;
    Ok(())
}

/// The nodes whose first sub-node is a property typed as one node class in PHP.
fn typed_slot(kind: &str) -> Option<&'static str> {
    match kind {
        "DoctrineArgument" => Some("IdentifierTypeNode"),
        "ExtendsTagValueNode" => Some("GenericTypeNode"),
        _ => None,
    }
}

pub fn contains(tree: &Tree, n: NodeId, target: NodeId) -> bool {
    let mut found = false;
    super::walk(tree, n, &mut |c| {
        if c == target {
            found = true;
        }
    });
    found
}

/// AnnotationHelper::fixAnnotation: the format preserving print of the doc
/// comment root, parsed from toks, with target swapped for fixed. None where
/// the printer throws.
pub fn fix_annotation(
    tree: &mut Tree,
    root: NodeId,
    toks: &[Token],
    newline: &str,
    target: NodeId,
    fixed: NodeId,
) -> Option<String> {
    let clone = clone_node(tree, root);
    for tag in tree.list(clone, 0).to_vec() {
        let orig = tree.node(tag).orig;
        if tree.node(tag).kind == "PhpDocTagNode" && orig.is_some_and(|o| contains(tree, o, target))
        {
            replace_in(tree, tag, target, fixed).ok()?;
            break;
        }
    }
    print_format_preserving(tree, clone, root, toks, newline)
}

/// fix_annotation with target, an identifier or a constant fetch, swapped for
/// a node of its class named replacement.
pub fn fix(
    tree: &mut Tree,
    root: NodeId,
    toks: &[Token],
    target: NodeId,
    replacement: &str,
) -> Option<String> {
    let kind = tree.node(target).kind;
    if kind != "IdentifierTypeNode" && kind != "ConstFetchNode" {
        return None;
    }
    let fixed = tree.add(kind, Vec::new());
    tree.node_mut(fixed).name = replacement.to_string();
    let newline = first_newline(toks);
    fix_annotation(tree, root, toks, newline, target, fixed)
}

/// The newline of the first end of line of a doc comment, what the parser's
/// TokenIterator detects as its newline.
pub fn first_newline(toks: &[Token]) -> &'static str {
    for t in toks {
        if t.t != TokType::PhpdocEol {
            continue;
        }
        if t.v.starts_with("\r\n") {
            return "\r\n";
        }
        if t.v.starts_with('\n') {
            return "\n";
        }
    }
    ""
}

/// Printer::print, as AnnotationTypeHelper::print uses it; None for a node the
/// port cannot print.
pub fn print(tree: &Tree, id: NodeId) -> Option<String> {
    let pr = Printer {
        t: tree,
        toks: &[],
        newline: "",
        line_start: "\n *".to_string(),
    };
    pr.print(id).ok()
}

/// Printer::printFormatPreserving of the clone node of the doc comment orig,
/// parsed from toks with newline detected.
pub fn print_format_preserving(
    tree: &Tree,
    node: NodeId,
    orig: NodeId,
    toks: &[Token],
    newline: &str,
) -> Option<String> {
    let mut pr = Printer {
        t: tree,
        toks,
        newline,
        line_start: String::new(),
    };
    pr.line_start = pr.detect_line_start();
    let run = || -> Res<String> {
        let mut index = 0;
        if let Some(res) = pr.array(
            tree.list(node, 0),
            tree.list(orig, 0),
            &mut index,
            "PhpDocNode",
            0,
        )? {
            return Ok(res + &pr.content(index, toks.len() as isize)?);
        }
        pr.print(node)
    };
    run().ok()
}

struct Printer<'a> {
    t: &'a Tree,
    toks: &'a [Token],
    newline: &'a str,
    line_start: String,
}

/// The sub-nodes the printer's maps refer to, by position.
fn field_names(kind: &str) -> &'static [&'static str] {
    match kind {
        "PhpDocNode" => &["children"],
        "UnionTypeNode" | "IntersectionTypeNode" => &["types"],
        "ArrayShapeNode" => &["items", "unsealedType"],
        "ObjectShapeNode" => &["items"],
        "CallableTypeNode" => &["identifier", "templateTypes", "parameters", "returnType"],
        "GenericTypeNode" => &["type", "genericTypes"],
        "ConstExprArrayNode" => &["items"],
        "MethodTagValueNode" => &["returnType", "templateTypes", "parameters"],
        "DoctrineArray" => &["items"],
        "DoctrineAnnotation" => &["arguments"],
        "ArrayTypeNode" => &["type"],
        "OffsetAccessTypeNode" => &["type", "offset"],
        "NullableTypeNode" => &["type"],
        "ConditionalTypeNode" => &["subjectType", "targetType", "if", "else"],
        _ => &[],
    }
}

pub fn map_key(kind: &str, field: usize) -> String {
    match field_names(kind).get(field) {
        Some(name) => format!("{kind}->{name}"),
        None => format!("{kind}->"),
    }
}

fn list_insertion(key: &str) -> Option<&'static str> {
    Some(match key {
        "PhpDocNode->children" => "\n * ",
        "UnionTypeNode->types" => "|",
        "IntersectionTypeNode->types" => "&",
        "ArrayShapeNode->items"
        | "ObjectShapeNode->items"
        | "CallableTypeNode->parameters"
        | "CallableTypeNode->templateTypes"
        | "GenericTypeNode->genericTypes"
        | "ConstExprArrayNode->items"
        | "MethodTagValueNode->parameters"
        | "DoctrineArray->items"
        | "DoctrineAnnotation->arguments" => ", ",
        _ => return None,
    })
}

fn empty_list_insertion(key: &str) -> Option<&'static str> {
    Some(match key {
        "CallableTypeNode->parameters" | "DoctrineAnnotation->arguments" => "(",
        "ArrayShapeNode->items" | "ObjectShapeNode->items" | "DoctrineArray->items" => "{",
        _ => return None,
    })
}

fn parentheses(key: &str) -> &'static [&'static str] {
    match key {
        "CallableTypeNode->returnType" => {
            &["CallableTypeNode", "UnionTypeNode", "IntersectionTypeNode"]
        }
        "ArrayTypeNode->type" => &[
            "CallableTypeNode",
            "UnionTypeNode",
            "IntersectionTypeNode",
            "ConstTypeNode",
            "NullableTypeNode",
        ],
        "OffsetAccessTypeNode->type" => &[
            "CallableTypeNode",
            "UnionTypeNode",
            "IntersectionTypeNode",
            "NullableTypeNode",
        ],
        "NullableTypeNode->type" | "ConditionalTypeNode->subjectType" => {
            &["UnionTypeNode", "IntersectionTypeNode", "NullableTypeNode"]
        }
        _ => &[],
    }
}

fn parentheses_list(key: &str) -> &'static [&'static str] {
    match key {
        "IntersectionTypeNode->types" | "UnionTypeNode->types" => {
            &["IntersectionTypeNode", "UnionTypeNode", "NullableTypeNode"]
        }
        _ => &[],
    }
}

fn field_list(f: &Field) -> &[NodeId] {
    match f {
        Field::List(l) => l,
        Field::Node(_) => &[],
    }
}

fn field_node(f: &Field) -> Option<NodeId> {
    match f {
        Field::Node(n) => *n,
        Field::List(_) => None,
    }
}

/// PHP's === of two lists of nodes.
pub fn same_list(a: &[NodeId], b: &[NodeId]) -> bool {
    a == b
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffType {
    Keep,
    Remove,
    Add,
    Replace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiffElem {
    pub typ: DiffType,
    pub old: Option<NodeId>,
    pub new: Option<NodeId>,
}

/// Differ::diffWithReplacements from old to new, where a new node equals the
/// old one it is a clone of.
pub fn diff(tree: &Tree, old: &[NodeId], new: &[NodeId]) -> Vec<DiffElem> {
    use std::collections::HashMap;
    let equal = |a: NodeId, b: NodeId| tree.node(b).orig == Some(a);
    let (n, m) = (old.len() as isize, new.len() as isize);
    let get = |v: &HashMap<isize, isize>, k: isize| v.get(&k).copied().unwrap_or(0);
    let mut v: HashMap<isize, isize> = HashMap::from([(1, 0)]);
    let mut trace: Vec<HashMap<isize, isize>> = Vec::new();
    let (mut x, mut y) = (0isize, 0isize);
    'outer: for d in 0..=n + m {
        trace.push(v.clone());
        let mut k = -d;
        while k <= d {
            x = if k == -d || k != d && get(&v, k - 1) < get(&v, k + 1) {
                get(&v, k + 1)
            } else {
                get(&v, k - 1) + 1
            };
            y = x - k;
            while x < n && y < m && equal(old[x as usize], new[y as usize]) {
                x += 1;
                y += 1;
            }
            v.insert(k, x);
            if x >= n && y >= m {
                break 'outer;
            }
            k += 2;
        }
    }
    let mut result = Vec::new();
    for (d, v) in trace.iter().enumerate().rev() {
        let d = d as isize;
        let k = x - y;
        let prev_k = if k == -d || k != d && get(v, k - 1) < get(v, k + 1) {
            k + 1
        } else {
            k - 1
        };
        let prev_x = get(v, prev_k);
        let prev_y = prev_x - prev_k;
        while x > prev_x && y > prev_y {
            result.push(DiffElem {
                typ: DiffType::Keep,
                old: Some(old[(x - 1) as usize]),
                new: Some(new[(y - 1) as usize]),
            });
            x -= 1;
            y -= 1;
        }
        if d == 0 {
            break;
        }
        while x > prev_x {
            result.push(DiffElem {
                typ: DiffType::Remove,
                old: Some(old[(x - 1) as usize]),
                new: None,
            });
            x -= 1;
        }
        while y > prev_y {
            result.push(DiffElem {
                typ: DiffType::Add,
                old: None,
                new: Some(new[(y - 1) as usize]),
            });
            y -= 1;
        }
    }
    result.reverse();
    // coalesce equal-length sequences of remove+add into replace
    let mut out = Vec::new();
    let mut i = 0;
    while i < result.len() {
        if result[i].typ != DiffType::Remove {
            out.push(result[i]);
            i += 1;
            continue;
        }
        let mut j = i;
        while j < result.len() && result[j].typ == DiffType::Remove {
            j += 1;
        }
        let mut k = j;
        while k < result.len() && result[k].typ == DiffType::Add {
            k += 1;
        }
        if j - i == k - j {
            for l in 0..j - i {
                out.push(DiffElem {
                    typ: DiffType::Replace,
                    old: result[i + l].old,
                    new: result[j + l].new,
                });
            }
        } else {
            out.extend_from_slice(&result[i..k]);
        }
        i = k;
    }
    out
}

impl Printer<'_> {
    fn nl(&self) -> &str {
        if self.newline.is_empty() {
            "\n"
        } else {
            self.newline
        }
    }

    fn kind(&self, id: NodeId) -> &'static str {
        self.t.node(id).kind
    }

    fn st(&self, id: NodeId) -> isize {
        self.t.node(id).start.map_or(-1, |v| v as isize)
    }

    fn en(&self, id: NodeId) -> isize {
        self.t.node(id).end.map_or(-1, |v| v as isize)
    }

    /// TokenIterator::getContentBetween.
    fn content(&self, start: isize, end: isize) -> Res<String> {
        if start < 0 || end > self.toks.len() as isize {
            return Err(PrintError);
        }
        let mut b = String::new();
        for i in start..end {
            b.push_str(&self.toks[i as usize].v);
        }
        Ok(b)
    }

    /// TokenIterator::hasParentheses.
    fn has_parentheses(&self, start: isize, end: isize) -> bool {
        let ws = |t: TokType| t == TokType::HorizontalWs || t == TokType::PhpdocEol;
        let mut before = false;
        let mut i = start - 1;
        while i >= 0 {
            let t = self.toks[i as usize].t;
            if t == TokType::OpenParentheses {
                before = true;
                break;
            }
            if !ws(t) {
                break;
            }
            i -= 1;
        }
        if !before {
            return false;
        }
        let mut i = end + 1;
        while i < self.toks.len() as isize {
            let t = self.toks[i as usize].t;
            if t == TokType::CloseParentheses {
                return true;
            }
            if !ws(t) {
                break;
            }
            i += 1;
        }
        false
    }

    fn detect_line_start(&self) -> String {
        for t in self.toks {
            if t.t != TokType::PhpdocEol {
                continue;
            }
            if let Some(p) = t.v.find('*') {
                return t.v[..=p].to_string();
            }
        }
        format!("{} *", self.nl())
    }

    /// Printer::printNodeFormatPreserving.
    fn node(&self, n: NodeId) -> Res<String> {
        let Some(o) = self.t.node(n).orig else {
            return self.replacement(n);
        };
        let kind = self.kind(n);
        if kind != self.kind(o) || self.st(o) < 0 || self.en(o) < 0 {
            return Err(PrintError);
        }
        let mut b = String::new();
        let mut pos = self.st(o);
        let mut fields: Vec<(usize, &Field)> = self.t.node(n).fields.iter().enumerate().collect();
        if kind == "ArrayShapeUnsealedTypeNode" {
            // the key is the second field, but it is written first
            fields.reverse();
        }
        for (i, f) in fields {
            let of = &self.t.node(o).fields[i];
            if let Field::List(list) = f {
                let olist = field_list(of);
                if same_list(list, olist) {
                    continue;
                }
                match self.array(list, olist, &mut pos, kind, i)? {
                    Some(res) => b.push_str(&res),
                    None => return self.replacement(n),
                }
                continue;
            }
            let sub = field_node(f);
            let Some(osub) = field_node(of) else {
                if sub.is_none() {
                    continue;
                }
                return self.replacement(n);
            };
            if self.st(osub) < 0 || self.en(osub) < 0 {
                return Err(PrintError);
            }
            if self.en(osub) < self.st(osub) {
                // the original sub-node has no tokens, e.g. a Doctrine annotation without arguments
                if let Some(sub) = sub
                    && (self.t.node(sub).orig == Some(osub)
                        || self.print(sub)? == self.print(osub)?)
                {
                    continue;
                }
                return self.replacement(n);
            }
            let Some(sub) = sub else {
                return self.replacement(n);
            };
            b.push_str(&self.content(pos, self.st(osub))?);
            let key = map_key(kind, i);
            let list = parentheses(&key);
            let mut need = list.contains(&self.kind(sub));
            if let Some(so) = self.t.node(sub).orig {
                need = need && !list.contains(&self.kind(so));
            }
            let add = need && !self.has_parentheses(self.st(osub), self.en(osub));
            if add {
                b.push('(');
            }
            b.push_str(&self.node(sub)?);
            if add {
                b.push(')');
            }
            pos = self.en(osub) + 1;
        }
        b.push_str(&self.content(pos, self.en(o) + 1)?);
        Ok(b)
    }

    /// Printer::printArrayFormatPreserving; None where upstream returns null.
    fn array(
        &self,
        nodes: &[NodeId],
        orig: &[NodeId],
        index: &mut isize,
        parent: &str,
        field: usize,
    ) -> Res<Option<String>> {
        let diff = diff(self.t, orig, nodes);
        let key = map_key(parent, field);
        let has_insert = list_insertion(&key).is_some();
        let mut insert = list_insertion(&key).unwrap_or("").to_string();
        let mut result = String::new();
        let mut before_first_keep_or_replace = true;
        let mut skip_removed_node = false;
        let mut delayed: Vec<NodeId> = Vec::new();
        let mut insert_newline = false;
        let (multiline, mut before, mut after) = self.is_multiline(*index, orig)?;
        if has_insert && insert == "\n * " {
            if let Some((b, a)) = self.detect_last_child_indent(orig) {
                before = b;
                after = a;
            }
            insert = format!("{}{before}*{after}", self.nl());
        }
        let line_break = format!("{}{before}*{after}", self.nl());
        let parens = |kind: &str| parentheses_list(&key).contains(&kind);
        for (i, d) in diff.iter().enumerate() {
            match d.typ {
                DiffType::Keep | DiffType::Replace => {
                    before_first_keep_or_replace = false;
                    let (item, o) = (req(d.new)?, req(d.old)?);
                    if self.st(o) < 0 || self.en(o) < 0 || self.st(o) < *index {
                        return Err(PrintError);
                    }
                    if skip_removed_node {
                        // the separator after the removed first item belongs to it
                        skip_removed_node = false;
                    } else {
                        result.push_str(&self.content(*index, self.st(o))?);
                    }
                    for &add in &delayed {
                        let p = parens(self.kind(add));
                        if p {
                            result.push('(');
                        }
                        append_node(&mut result, &self.node(add)?, &after);
                        if p {
                            result.push(')');
                        }
                        result.push_str(&insert);
                        if insert_newline {
                            result.push_str(&line_break);
                        }
                    }
                    delayed.clear();
                    let add = parens(self.kind(item))
                        && !parens(self.kind(o))
                        && !self.has_parentheses(self.st(o), self.en(o));
                    if add {
                        result.push('(');
                    }
                    result.push_str(&self.node(item)?);
                    if add {
                        result.push(')');
                    }
                    *index = self.en(o) + 1;
                }
                DiffType::Add => {
                    if !has_insert {
                        return Ok(None);
                    }
                    let item = req(d.new)?;
                    if insert == ", " && multiline {
                        insert = ",".to_string();
                        insert_newline = true;
                    }
                    if before_first_keep_or_replace {
                        // will be inserted at the next "replace" or "keep" element
                        delayed.push(item);
                        continue;
                    }
                    let end = *index - 1;
                    result.push_str(&insert);
                    if insert_newline {
                        result.push_str(&line_break);
                    }
                    let p = parens(self.kind(item));
                    if p {
                        result.push('(');
                    }
                    append_node(&mut result, &self.node(item)?, &after);
                    if p {
                        result.push(')');
                    }
                    *index = end + 1;
                }
                DiffType::Remove => {
                    let o = req(d.old)?;
                    if self.st(o) < 0 || self.en(o) < 0 {
                        return Err(PrintError);
                    }
                    if i == 0 {
                        // removing from the start keeps the tokens before the node and drops those after it
                        if key == "PhpDocNode->children" {
                            // the line of the removed child is dropped, the next child keeps its own line
                            for j in *index..self.st(o) {
                                let t = &self.toks[j as usize];
                                if t.t == TokType::PhpdocEol {
                                    break;
                                }
                                result.push_str(&t.v);
                            }
                        } else {
                            result.push_str(&self.content(*index, self.st(o))?);
                            skip_removed_node = true;
                        }
                    }
                    *index = self.en(o) + 1;
                }
            }
        }
        if !delayed.is_empty() {
            let Some(find) = empty_list_insertion(&key) else {
                return Ok(None);
            };
            while *index < self.toks.len() as isize {
                let v = &self.toks[*index as usize].v;
                result.push_str(v);
                *index += 1;
                if v == find {
                    break;
                }
            }
            for (j, &add) in delayed.iter().enumerate() {
                if j > 0 {
                    result.push_str(&insert);
                    if insert_newline {
                        result.push_str(&line_break);
                    }
                }
                append_node(&mut result, &self.node(add)?, &after);
            }
        }
        Ok(Some(result))
    }

    fn is_multiline(&self, initial: isize, nodes: &[NodeId]) -> Res<(bool, String, String)> {
        let mut multiline = nodes.len() > 1;
        let mut pos = initial;
        let mut all = String::new();
        for &n in nodes {
            let end = self.en(n) + 1;
            let text = self.content(pos, end)?;
            if !text.contains('\n') {
                // a newline is required between every item
                multiline = false;
            }
            all.push_str(&text);
            pos = end;
        }
        let matches = indent_matches(&all);
        if matches.is_empty() {
            return Ok((multiline, " ".to_string(), "  ".to_string()));
        }
        let (mut before, mut after) = ("", "");
        for (b, a) in matches {
            if b.len() > before.len() {
                before = b;
            }
            if a.len() > after.len() {
                after = a;
            }
        }
        let before = if before.is_empty() { " " } else { before };
        let after = if after.is_empty() { "  " } else { after };
        Ok((multiline, before.to_string(), after.to_string()))
    }

    /// The indentation around the asterisk on the line where the last child of
    /// a doc comment starts.
    fn detect_last_child_indent(&self, nodes: &[NodeId]) -> Option<(String, String)> {
        let len = self.toks.len() as isize;
        for &node in nodes.iter().rev() {
            let mut index = self.st(node) - 1;
            let mut line_start = String::new();
            while index >= 0 && index < len && self.toks[index as usize].t == TokType::HorizontalWs
            {
                line_start.insert_str(0, &self.toks[index as usize].v);
                index -= 1;
            }
            if index < 0 || index >= len || self.toks[index as usize].t != TokType::PhpdocEol {
                continue;
            }
            line_start.insert_str(0, &self.toks[index as usize].v);
            if let Some(m) = last_indent_match(&line_start) {
                return Some(m);
            }
        }
        None
    }

    /// Printer::printReplacement.
    fn replacement(&self, n: NodeId) -> Res<String> {
        if self.kind(n) == "DoctrineTagValueNode" {
            return Err(PrintError);
        }
        Ok(self.add_line_starts(&self.print(n)?))
    }

    /// Puts back the asterisk the parser removes at the start of each line of
    /// a text.
    fn add_line_starts(&self, s: &str) -> String {
        if !s.contains('\n') {
            return s.to_string();
        }
        let s = s.as_bytes();
        let mut b: Vec<u8> = Vec::with_capacity(s.len());
        let mut i = 0;
        while i < s.len() {
            if s[i] == b'\r' && i + 1 < s.len() && s[i + 1] == b'\n' {
                i += 1;
            } else if s[i] != b'\n' {
                b.push(s[i]);
                i += 1;
                continue;
            }
            b.extend_from_slice(self.line_start.as_bytes());
            if i + 1 < s.len() && s[i + 1] != b'\r' && s[i + 1] != b'\n' {
                b.push(b' ');
            }
            i += 1;
        }
        String::from_utf8(b).expect("only ASCII bytes are dropped")
    }

    /// Printer::print for the nodes of types; the others throw.
    fn print(&self, n: NodeId) -> Res<String> {
        let node = self.t.node(n);
        match node.kind {
            "CallableTypeParameterNode" => {
                let mut s = self.print(req(self.t.child(n, 0))?)? + " ";
                if node.has(REFERENCE) {
                    s.push('&');
                }
                if node.has(VARIADIC) {
                    s.push_str("...");
                }
                let mut s = trim(&(s + &node.text)).to_string();
                if node.has(OPTIONAL) {
                    s.push('=');
                }
                return Ok(s);
            }
            "ArrayShapeUnsealedTypeNode" => {
                let value = self.print_type(req(self.t.child(n, 0))?)?;
                if let Some(key) = self.t.child(n, 1) {
                    return Ok(format!("<{}, {value}>", self.print_type(key)?));
                }
                return Ok(format!("<{value}>"));
            }
            "ArrayShapeItemNode" | "ObjectShapeItemNode" => {
                let value = req(self.t.child(n, 1))?;
                let Some(key) = self.t.child(n, 0) else {
                    return self.print_type(value);
                };
                let optional = if node.has(OPTIONAL) { "?" } else { "" };
                return Ok(format!(
                    "{}{optional}: {}",
                    self.print(key)?,
                    self.print_type(value)?
                ));
            }
            "TemplateTagValueNode" => {
                let mut s = node.name.clone();
                if let Some(bound) = self.t.child(n, 0) {
                    s += &format!(" of {}", self.print_type(bound)?);
                }
                if let Some(lower) = self.t.child(n, 2) {
                    s += &format!(" super {}", self.print_type(lower)?);
                }
                if let Some(def) = self.t.child(n, 1) {
                    s += &format!(" = {}", self.print_type(def)?);
                }
                return Ok(trim(&(s + " ")).to_string());
            }
            _ => {}
        }
        if node.kind.starts_with("ConstExpr") || node.kind == "ConstFetchNode" {
            return const_expr(self.t, n);
        }
        self.print_type(n)
    }

    fn print_type(&self, n: NodeId) -> Res<String> {
        let node = self.t.node(n);
        let list = |field: usize| -> Res<Vec<String>> {
            self.t
                .list(n, field)
                .iter()
                .map(|&c| self.print(c))
                .collect()
        };
        let child = |field: usize| req(self.t.child(n, field));
        Ok(match node.kind {
            "ArrayShapeNode" => {
                let mut items = list(0)?;
                if node.has(UNSEALED) {
                    let unsealed = match self.t.child(n, 1) {
                        Some(u) => self.print(u)?,
                        None => String::new(),
                    };
                    items.push(format!("...{unsealed}"));
                }
                format!("{}{{{}}}", node.text, items.join(", "))
            }
            "ArrayTypeNode" => self.offset_access_type(child(0)?)? + "[]",
            "CallableTypeNode" => {
                let ret = child(3)?;
                let return_type = match self.kind(ret) {
                    "CallableTypeNode" | "UnionTypeNode" | "IntersectionTypeNode" => {
                        format!("({})", self.print_type(ret)?)
                    }
                    _ => self.print_type(ret)?,
                };
                let templates = list(1)?;
                let template = if templates.is_empty() {
                    String::new()
                } else {
                    format!("<{}>", templates.join(", "))
                };
                format!(
                    "{}{template}({}): {return_type}",
                    self.print_type(child(0)?)?,
                    list(2)?.join(", ")
                )
            }
            "ConditionalTypeForParameterNode" => format!(
                "({} {} {} ? {} : {})",
                node.text,
                is(self.t, n),
                self.print_type(child(0)?)?,
                self.print_type(child(1)?)?,
                self.print_type(child(2)?)?
            ),
            "ConditionalTypeNode" => {
                let subject = child(0)?;
                let mut s = self.print_type(subject)?;
                if matches!(
                    self.kind(subject),
                    "UnionTypeNode" | "IntersectionTypeNode" | "NullableTypeNode"
                ) {
                    s = format!("({s})");
                }
                format!(
                    "({s} {} {} ? {} : {})",
                    is(self.t, n),
                    self.print_type(child(1)?)?,
                    self.print_type(child(2)?)?,
                    self.print_type(child(3)?)?
                )
            }
            "ConstTypeNode" => const_expr(self.t, child(0)?)?,
            "GenericTypeNode" => {
                let mut types = Vec::new();
                for (i, &t) in self.t.list(n, 1).iter().enumerate() {
                    let variance = node.variances.get(i).map_or("invariant", String::as_str);
                    types.push(match variance {
                        "invariant" => self.print_type(t)?,
                        "bivariant" => "*".to_string(),
                        _ => format!("{variance} {}", self.print(t)?),
                    });
                }
                format!("{}<{}>", self.print_type(child(0)?)?, types.join(", "))
            }
            "IdentifierTypeNode" => node.name.clone(),
            "IntersectionTypeNode" | "UnionTypeNode" => {
                let mut items = Vec::new();
                for &t in self.t.list(n, 0) {
                    items.push(match self.kind(t) {
                        "IntersectionTypeNode" | "UnionTypeNode" | "NullableTypeNode" => {
                            format!("({})", self.print_type(t)?)
                        }
                        _ => self.print_type(t)?,
                    });
                }
                items.join(if node.kind == "IntersectionTypeNode" {
                    "&"
                } else {
                    "|"
                })
            }
            "InvalidTypeNode" => "*Invalid type*".to_string(),
            "NullableTypeNode" => {
                let inner = child(0)?;
                match self.kind(inner) {
                    "IntersectionTypeNode" | "UnionTypeNode" | "NullableTypeNode" => {
                        format!("?({})", self.print_type(inner)?)
                    }
                    _ => format!("?{}", self.print_type(inner)?),
                }
            }
            "ObjectShapeNode" => format!("object{{{}}}", list(0)?.join(", ")),
            "OffsetAccessTypeNode" => format!(
                "{}[{}]",
                self.offset_access_type(child(0)?)?,
                self.print_type(child(1)?)?
            ),
            "ThisTypeNode" => "$this".to_string(),
            _ => return Err(PrintError),
        })
    }

    fn offset_access_type(&self, n: NodeId) -> Res<String> {
        match self.kind(n) {
            "CallableTypeNode" | "UnionTypeNode" | "IntersectionTypeNode" | "NullableTypeNode" => {
                Ok(format!("({})", self.print_type(n)?))
            }
            _ => self.print_type(n),
        }
    }
}

/// appendNode: a new empty line in a docblock is " *", without the space after
/// the asterisk.
fn append_node(result: &mut String, printed: &str, after: &str) {
    let line_start = format!("*{after}");
    if !printed.is_empty() || after.is_empty() || !result.ends_with(&line_start) {
        result.push_str(printed);
        return;
    }
    result.truncate(result.len() - after.len());
}

/// The matches of `\n([\t ]*)\*( *)`.
fn indent_matches(s: &str) -> Vec<(&str, &str)> {
    let b = s.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\n' {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < b.len() && (b[j] == b'\t' || b[j] == b' ') {
            j += 1;
        }
        if j >= b.len() || b[j] != b'*' {
            i += 1;
            continue;
        }
        let mut k = j + 1;
        while k < b.len() && b[k] == b' ' {
            k += 1;
        }
        out.push((&s[i + 1..j], &s[j + 1..k]));
        i = k;
    }
    out
}

/// The match of `\n([\t ]*)\*([\t ]*)$`.
fn last_indent_match(s: &str) -> Option<(String, String)> {
    let p = s.rfind('\n')?;
    let tail = &s[p + 1..];
    let star = tail.find(|c| c != '\t' && c != ' ')?;
    if tail.as_bytes()[star] != b'*' {
        return None;
    }
    let rest = &tail[star + 1..];
    if !rest.bytes().all(|c| c == b'\t' || c == b' ') {
        return None;
    }
    Some((tail[..star].to_string(), rest.to_string()))
}

pub fn is(tree: &Tree, n: NodeId) -> &'static str {
    if tree.node(n).has(NEGATED) {
        "is not"
    } else {
        "is"
    }
}

/// The __toString of a ConstExprNode.
pub fn const_expr(tree: &Tree, n: NodeId) -> Result<String, PrintError> {
    let node = tree.node(n);
    match node.kind {
        "ConstExprIntegerNode"
        | "ConstExprFloatNode"
        | "ConstExprStringNode"
        | "ConstExprScalarNode" => Ok(node.text.clone()),
        "ConstFetchNode" => {
            if node.class_name.is_empty() {
                Ok(node.name.clone())
            } else {
                Ok(format!("{}::{}", node.class_name, node.name))
            }
        }
        "ConstExprArrayNode" => {
            let items: Res<Vec<String>> = tree
                .list(n, 0)
                .iter()
                .map(|&i| const_expr(tree, i))
                .collect();
            Ok(format!("[{}]", items?.join(", ")))
        }
        "ConstExprArrayItemNode" => {
            let value = const_expr(tree, req(tree.child(n, 1))?)?;
            match tree.child(n, 0) {
                Some(key) => Ok(format!("{} => {value}", const_expr(tree, key)?)),
                None => Ok(value),
            }
        }
        _ => Err(PrintError),
    }
}

/// PHP's trim.
pub fn trim(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}

/// What the ConstExprStringNode of a quoted string token prints as:
/// StringUnescaper::unescapeString, then ConstExprStringNode::__toString.
pub fn string_text(t: &Token) -> String {
    let raw = &t.v[1..t.v.len() - 1];
    if t.t == TokType::SingleQuotedString {
        let value = raw.replace("\\\\", "\\").replace("\\'", "'");
        return format!("'{}'", addcslashes(&value, "'\\"));
    }
    let value = unescape_double(&raw.replace("\\\"", "\""));
    format!("\"{}\"", escape_double(&value))
}

pub fn addcslashes(s: &str, chars: &str) -> String {
    let mut b = String::with_capacity(s.len());
    for c in s.chars() {
        if c.is_ascii() && chars.contains(c) {
            b.push('\\');
        }
        b.push(c);
    }
    b
}

fn take_while(b: &[u8], from: usize, max: usize, ok: impl Fn(u8) -> bool) -> usize {
    let mut j = from;
    while j < b.len() && j - from < max && ok(b[j]) {
        j += 1;
    }
    j
}

/// The unescaping of `\\([\\nrtfve]|[xX][0-9a-fA-F]{1,2}|[0-7]{1,3}|u\{([0-9a-fA-F]+)\})`;
/// bytes, as the result may not be UTF-8.
pub fn unescape_double(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] != b'\\' || i + 1 >= b.len() {
            out.push(b[i]);
            i += 1;
            continue;
        }
        let c = b[i + 1];
        let simple = match c {
            b'\\' => Some(b'\\'),
            b'n' => Some(b'\n'),
            b'r' => Some(b'\r'),
            b't' => Some(b'\t'),
            b'f' => Some(0x0C),
            b'v' => Some(0x0B),
            b'e' => Some(0x1B),
            _ => None,
        };
        if let Some(v) = simple {
            out.push(v);
            i += 2;
            continue;
        }
        if c == b'x' || c == b'X' {
            let end = take_while(b, i + 2, 2, |c| c.is_ascii_hexdigit());
            if end > i + 2 {
                out.push(u8::from_str_radix(&s[i + 2..end], 16).unwrap_or(0));
                i = end;
                continue;
            }
        }
        let end = take_while(b, i + 1, 3, |c| (b'0'..=b'7').contains(&c));
        if end > i + 1 {
            let v = u16::from_str_radix(&s[i + 1..end], 8).unwrap_or(0);
            out.push(v as u8);
            i = end;
            continue;
        }
        if c == b'u' && i + 2 < b.len() && b[i + 2] == b'{' {
            let end = take_while(b, i + 3, usize::MAX, |c| c.is_ascii_hexdigit());
            if end > i + 3 && end < b.len() && b[end] == b'}' {
                let v = u64::from_str_radix(&s[i + 3..end], 16).unwrap_or(u64::MAX);
                out.extend_from_slice(&code_point_to_utf8(v));
                i = end + 1;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

pub fn code_point_to_utf8(n: u64) -> Vec<u8> {
    if n <= 0x7F {
        vec![n as u8]
    } else if n <= 0x7FF {
        vec![(n >> 6) as u8 + 0xC0, (n & 0x3F) as u8 + 0x80]
    } else if n <= 0xFFFF {
        vec![
            (n >> 12) as u8 + 0xE0,
            (n >> 6 & 0x3F) as u8 + 0x80,
            (n & 0x3F) as u8 + 0x80,
        ]
    } else if n <= 0x1F_FFFF {
        vec![
            (n >> 18) as u8 + 0xF0,
            (n >> 12 & 0x3F) as u8 + 0x80,
            (n >> 6 & 0x3F) as u8 + 0x80,
            (n & 0x3F) as u8 + 0x80,
        ]
    } else {
        vec![0xEF, 0xBF, 0xBD]
    }
}

/// The length of the valid UTF-8 sequence at the start of b, Go's
/// utf8.DecodeRune, or 0 where it is invalid.
fn utf8_len(b: &[u8]) -> usize {
    let len = match b[0] {
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => return 0,
    };
    if b.len() < len || std::str::from_utf8(&b[..len]).is_err() {
        return 0;
    }
    len
}

/// ConstExprStringNode::escapeDoubleQuotedString.
pub fn escape_double(s: &[u8]) -> String {
    let mut b = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        match c {
            b'\n' => b.push_str("\\n"),
            b'\r' => b.push_str("\\r"),
            b'\t' => b.push_str("\\t"),
            0x0C => b.push_str("\\f"),
            0x0B => b.push_str("\\v"),
            b'$' | b'"' | b'\\' => {
                b.push('\\');
                b.push(c as char);
            }
            _ if c < 0x80 => {
                if c <= 0x08 || (0x0E..=0x1F).contains(&c) {
                    b.push_str(&format!("\\x{c:02x}"));
                } else {
                    b.push(c as char);
                }
            }
            _ => {
                let size = utf8_len(&s[i..]);
                if size == 0 {
                    b.push_str(&format!("\\x{c:02x}"));
                    i += 1;
                    continue;
                }
                b.push_str(std::str::from_utf8(&s[i..i + size]).expect("checked above"));
                i += size;
                continue;
            }
        }
        i += 1;
    }
    b
}

#[cfg(test)]
mod tests {
    use super::super::{nodes_by_type, parse_with_newline};
    use super::*;

    fn parse(doc: &str) -> (Tree, NodeId, Vec<Token>, String) {
        let (root, toks, newline) = parse_with_newline(doc);
        let (tree, root) = root.expect("parses");
        (tree, root, toks, newline)
    }

    fn ident(tree: &Tree, root: NodeId, name: &str) -> NodeId {
        nodes_by_type(tree, root, "IdentifierTypeNode")
            .into_iter()
            .find(|&id| tree.node(id).name == name)
            .expect("identifier")
    }

    #[test]
    fn fixes_an_identifier() {
        let (mut tree, root, toks, _) = parse("/** @param int $a */");
        let target = ident(&tree, root, "int");
        assert_eq!(
            fix(&mut tree, root, &toks, target, "string").as_deref(),
            Some("/** @param string $a */")
        );
    }

    fn without_member(doc: &str, name: &str) -> Option<String> {
        let (mut tree, root, toks, newline) = parse(doc);
        let union = nodes_by_type(&tree, root, "UnionTypeNode")[0];
        let fixed = clone_node(&mut tree, union);
        let member = ident(&tree, root, name);
        let kept: Vec<NodeId> = tree
            .list(fixed, 0)
            .iter()
            .copied()
            .filter(|&c| tree.node(c).orig != Some(member))
            .collect();
        tree.node_mut(fixed).fields[0] = Field::List(kept);
        fix_annotation(&mut tree, root, &toks, &newline, union, fixed)
    }

    #[test]
    fn removes_a_union_member() {
        let doc = "/**\n * Text.\n *\n * @param int|string|null $a\n * @return void\n */";
        assert_eq!(
            without_member(doc, "string").as_deref(),
            Some("/**\n * Text.\n *\n * @param int|null $a\n * @return void\n */")
        );
        assert_eq!(
            without_member(doc, "int").as_deref(),
            Some("/**\n * Text.\n *\n * @param string|null $a\n * @return void\n */")
        );
    }

    #[test]
    fn prints_types() {
        let (tree, root, _, _) = parse(
            "/** @var array{a?: int, ...}|(Foo&Bar)|(callable(int): void)|Foo<covariant T>[] */",
        );
        let union = nodes_by_type(&tree, root, "UnionTypeNode")[0];
        assert_eq!(
            print(&tree, union).as_deref(),
            Some("array{a?: int, ...}|(Foo&Bar)|callable(int): void|Foo<covariant T>[]")
        );
    }

    #[test]
    fn escapes_strings() {
        let tok = |v: &str, t| Token {
            v: v.to_string(),
            t,
            line: 1,
        };
        assert_eq!(
            string_text(&tok(
                r#""a\x41\u{1F600}$\101\q""#,
                TokType::DoubleQuotedString
            )),
            r#""aA😀\$A\\q""#
        );
        assert_eq!(
            string_text(&tok(r"'it\'s \\ \n'", TokType::SingleQuotedString)),
            r"'it\'s \\ \\n'"
        );
        assert_eq!(escape_double(&[0xFF, b'\n', 0x01]), r"\xff\n\x01");
        assert_eq!(trim("\x0B a \0"), "a");
    }
}
