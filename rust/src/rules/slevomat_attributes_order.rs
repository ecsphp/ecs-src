use std::cmp::Ordering;

use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_names::Imports;
use crate::stream::Stream;
use crate::token::Kind;

/// Sorts the attribute groups of a target by the given order, where "Prefix\"
/// and "Prefix*" entries match more names, or alphabetically. Without options
/// it changes nothing.
#[derive(Clone, Default)]
pub struct AttributesOrder {
    order: Vec<String>,
    alphabetical: bool,
}

impl Fixer for AttributesOrder {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Attributes\AttributesOrderSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Attributes/AttributesOrderSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        if let Some(items) = options.get("order").and_then(Value::as_array) {
            configured.order = items
                .iter()
                .filter_map(Value::as_str)
                .map(|item| item.trim().trim_start_matches('\\').to_string())
                .collect();
        }
        if let Some(alphabetical) = options.get("orderAlphabetically").and_then(Value::as_bool) {
            configured.alphabetical = alphabetical;
        }
        Some(Box::new(configured))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        // upstream throws on a missing or a double order, so nothing is fixed
        if self.order.is_empty() != self.alphabetical {
            return false;
        }
        fix_file(s, |f| self.process(f))
    }
}

/// One attribute of a "#[...]" group: AttributeHelper's Attribute.
struct Attribute {
    opener: usize,
    name: Vec<u8>,
}

impl AttributesOrder {
    fn process(&self, f: &PhpcsFixer) {
        let mut imports = None;
        for open in 0..f.len() {
            if !is_attribute_open(f, open) || attribute_target(f, open).is_none() {
                continue;
            }
            if f.prev_non_space(open)
                .is_some_and(|before| f.kind(before) == Kind::AttributeEnd)
            {
                continue;
            }
            let mut groups = vec![attributes(f, open)];
            let mut last = f.closer(open).unwrap_or(open);
            while let Some(next) = f
                .next_non_space(last + 1)
                .filter(|&next| is_attribute_open(f, next))
            {
                groups.push(attributes(f, next));
                last = f.closer(next).unwrap_or(next);
            }
            if groups.iter().any(Vec::is_empty) {
                continue;
            }
            let mut expected: Vec<usize> = (0..groups.len()).collect();
            if self.alphabetical {
                expected.sort_by(|&a, &b| strnatcmp(&groups[a][0].name, &groups[b][0].name));
            } else {
                let imports = imports.get_or_insert_with(|| Imports::new(f));
                let positions: Vec<usize> = groups
                    .iter()
                    .map(|group| {
                        let resolved = imports.resolve_class_name(group[0].opener, &group[0].name);
                        let name = String::from_utf8_lossy(&resolved);
                        self.position(name.trim_start_matches('\\'))
                    })
                    .collect();
                expected.sort_by_key(|&group| positions[group]);
            }
            if expected.iter().enumerate().all(|(at, &group)| at == group) {
                continue;
            }
            let contents: Vec<Vec<u8>> = groups
                .iter()
                .map(|group| {
                    let opener = group[0].opener;
                    f.content_of(opener..f.closer(opener).unwrap_or(opener) + 1)
                })
                .collect();
            let same_line = f.line(open) == f.line(last);
            let indentation = f.indentation(open);
            f.changeset(|| {
                f.remove(open..last + 1);
                for (at, &group) in expected.iter().enumerate() {
                    if at != 0 {
                        f.add(open, if same_line { b" " } else { &indentation });
                    }
                    f.add(open, &contents[group]);
                    if !same_line && at != groups.len() - 1 {
                        f.replace(open, [f.text(open).as_slice(), f.eol].concat());
                    }
                }
            });
        }
    }

    /// The index of the first order entry that the name matches, or 999.
    fn position(&self, name: &str) -> usize {
        let matches = |entry: &String| {
            name == entry
                || (entry.ends_with('\\') && name.starts_with(entry.as_str()))
                || entry
                    .strip_suffix('*')
                    .is_some_and(|prefix| name.starts_with(prefix))
        };
        self.order.iter().position(matches).unwrap_or(999)
    }
}

fn is_attribute_open(f: &PhpcsFile, i: usize) -> bool {
    i < f.len() && f.kind(i) == Kind::AttributeStart && f.closer(i).is_some()
}

/// AttributeHelper::getAttributes for the group opened at open.
fn attributes(f: &PhpcsFile, open: usize) -> Vec<Attribute> {
    let Some(close) = f.closer(open) else {
        return Vec::new();
    };
    let effective_before_close = |from: usize| f.next_effective(from).filter(|&i| i < close);
    let mut out = Vec::new();
    let mut actual = Some(open);
    while let Some(at) = actual {
        let Some(start) = effective_before_close(at + 1) else {
            break;
        };
        let mut end = start;
        while f.is_name(end + 1) {
            end += 1;
        }
        let attribute = Attribute {
            opener: open,
            name: f.content_of(start..end + 1),
        };
        match effective_before_close(end + 1) {
            None => {
                out.push(attribute);
                return out;
            }
            Some(after) if f.is(after, b",") => {
                out.push(attribute);
                actual = Some(after);
            }
            Some(after) if f.is(after, b"(") && f.closer(after).is_some() => {
                let end = f.closer(after).unwrap_or(after);
                out.push(attribute);
                actual = effective_before_close(end + 1);
            }
            // upstream loops forever on such an attribute
            Some(_) => return out,
        }
    }
    out
}

/// AttributeHelper::getAttributeTarget.
fn attribute_target(f: &PhpcsFile, open: usize) -> Option<usize> {
    for i in open..f.len() {
        if f.is_variable(i) {
            return Some(i).filter(|&i| is_property(f, i) || closure_is_parameter(f, i));
        }
        if f.kind(i) != Kind::Keyword {
            continue;
        }
        let keyword = f.orig(i).to_ascii_lowercase();
        match keyword.as_slice() {
            b"class" | b"function" | b"fn" | b"const" | b"enum" | b"interface" | b"trait" => {
                return Some(i);
            }
            b"case" => {
                let enclosing = f.enclosing(i).filter(|&open| f.is(open, b"{"));
                if enclosing.is_some_and(|open| f.is_keyword(f.brace_owner(open), b"enum")) {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// PropertyHelper::isProperty for a variable after an attribute.
fn is_property(f: &PhpcsFile, variable: usize) -> bool {
    let mut p = f.prev(variable, |j| !f.is_empty(j) && !is_type_hint_token(f, j));
    if p.is_none() {
        return false;
    }
    if f.is_any_keyword(p, &[b"final", b"abstract"]) {
        return true;
    }
    if f.is_keyword(p, b"static") {
        p = p.and_then(|p| f.prev_effective(p));
    }
    if let Some(p) =
        p.filter(|&p| f.is_any_keyword(p, &[b"public", b"protected", b"private", b"readonly"]))
    {
        if f.around(p).any(|open| f.is(open, b"(")) {
            let Some(function) = (0..p).rev().find(|&j| f.is_keyword(j, b"function")) else {
                return true;
            };
            return function_paren_open(f, function)
                .and_then(|open| f.closer(open))
                .is_some_and(|close| close < p);
        }
        return true;
    }
    let Some(open) = f.around(variable).find(|&open| f.is(open, b"{")) else {
        return false;
    };
    if !f
        .brace_owner(open)
        .is_some_and(|owner| f.is_class_like(owner))
    {
        return false;
    }
    for j in (open + 1..variable).rev() {
        if f.is_any_keyword(j, &[b"function", b"fn"]) {
            return false;
        }
        if f.is_any(j, &[b";", b"{", b"}"]) {
            return true;
        }
    }
    true
}

/// A token of a property's type: a name, a type keyword, "?", "|", "&" or a
/// DNF parenthesis.
fn is_type_hint_token(f: &PhpcsFile, i: usize) -> bool {
    match f.kind(i) {
        Kind::Ident => true,
        Kind::Keyword => {
            let keyword = f.orig(i).to_ascii_lowercase();
            matches!(
                keyword.as_slice(),
                b"array" | b"callable" | b"self" | b"parent"
            )
        }
        Kind::Punct => matches!(f.orig(i), b"?" | b"|" | b"&" | b"(" | b")"),
        _ => false,
    }
}

/// The "(" of the parameters of the function at i.
fn function_paren_open(f: &PhpcsFile, i: usize) -> Option<usize> {
    let mut n = f.next_effective(i + 1);
    if f.is(n, b"&") {
        n = n.and_then(|n| f.next_effective(n + 1));
    }
    if f.is_keyword(i, b"function")
        && n.is_some_and(|n| matches!(f.kind(n), Kind::Ident | Kind::Keyword))
    {
        n = n.and_then(|n| f.next_effective(n + 1));
    }
    n.filter(|&n| f.is(n, b"(") && f.closer(n).is_some())
}

/// The variable at v is a parameter of a function or closure.
fn closure_is_parameter(f: &PhpcsFile, v: usize) -> bool {
    let Some(open) = f.around(v).find(|&open| f.is(open, b"(")) else {
        return false;
    };
    let mut p = f.prev_effective(open);
    if f.is(p, b"&") {
        p = p.and_then(|p| f.prev_effective(p));
    }
    if f.is_any_keyword(p, &[b"function", b"fn"]) {
        return true;
    }
    let Some(p) = p.filter(|&p| f.kind(p) == Kind::Ident) else {
        return false;
    };
    let mut q = f.prev_effective(p);
    if f.is(q, b"&") {
        q = q.and_then(|q| f.prev_effective(q));
    }
    f.is_keyword(q, b"function")
}

/// PHP's strnatcmp().
fn strnatcmp(a: &[u8], b: &[u8]) -> Ordering {
    if a.is_empty() || b.is_empty() {
        return a.len().cmp(&b.len());
    }
    let at = |s: &[u8], i: usize| s.get(i).copied().unwrap_or(0);
    let is_space = |c: u8| c == b' ' || (b'\t'..=b'\r').contains(&c);
    let (mut ap, mut bp) = (0, 0);
    let mut leading = true;
    loop {
        let (mut ca, mut cb) = (at(a, ap), at(b, bp));
        while leading && ca == b'0' && at(a, ap + 1).is_ascii_digit() {
            ap += 1;
            ca = a[ap];
        }
        while leading && cb == b'0' && at(b, bp + 1).is_ascii_digit() {
            bp += 1;
            cb = b[bp];
        }
        leading = false;
        while is_space(ca) {
            ap += 1;
            ca = at(a, ap);
        }
        while is_space(cb) {
            bp += 1;
            cb = at(b, bp);
        }
        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let result = if ca == b'0' || cb == b'0' {
                compare_left(a, &mut ap, b, &mut bp)
            } else {
                compare_right(a, &mut ap, b, &mut bp)
            };
            if result != Ordering::Equal {
                return result;
            }
            match (ap == a.len(), bp == b.len()) {
                (true, true) => return Ordering::Equal,
                (true, false) => return Ordering::Less,
                (false, true) => return Ordering::Greater,
                _ => {}
            }
            ca = a[ap];
            cb = b[bp];
        }
        if ca != cb {
            return ca.cmp(&cb);
        }
        ap += 1;
        bp += 1;
        match (ap >= a.len(), bp >= b.len()) {
            (true, true) => return Ordering::Equal,
            (true, false) => return Ordering::Less,
            (false, true) => return Ordering::Greater,
            _ => {}
        }
    }
}

/// Compares numbers of the same magnitude: the first different digit wins.
fn compare_right(a: &[u8], ap: &mut usize, b: &[u8], bp: &mut usize) -> Ordering {
    let mut bias = Ordering::Equal;
    loop {
        let da = a.get(*ap).is_some_and(u8::is_ascii_digit);
        let db = b.get(*bp).is_some_and(u8::is_ascii_digit);
        match (da, db) {
            (false, false) => return bias,
            (false, true) => return Ordering::Less,
            (true, false) => return Ordering::Greater,
            _ => {
                if bias == Ordering::Equal {
                    bias = a[*ap].cmp(&b[*bp]);
                }
            }
        }
        *ap += 1;
        *bp += 1;
    }
}

/// Compares fractional parts: the first different digit wins.
fn compare_left(a: &[u8], ap: &mut usize, b: &[u8], bp: &mut usize) -> Ordering {
    loop {
        let da = a.get(*ap).is_some_and(u8::is_ascii_digit);
        let db = b.get(*bp).is_some_and(u8::is_ascii_digit);
        match (da, db) {
            (false, false) => return Ordering::Equal,
            (false, true) => return Ordering::Less,
            (true, false) => return Ordering::Greater,
            _ => {
                let order = a[*ap].cmp(&b[*bp]);
                if order != Ordering::Equal {
                    return order;
                }
            }
        }
        *ap += 1;
        *bp += 1;
    }
}
