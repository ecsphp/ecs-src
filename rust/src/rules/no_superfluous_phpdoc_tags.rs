use std::collections::HashMap;

use crate::doc_lines::{annotations, has_tag, has_text};
use crate::doc_types::{tag_of, types_range};
use crate::docblock::Docblock;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::symbols::is_reserved_type;
use crate::tagged_comments::{skip, skip_space, variable_end};
use crate::text::{is_space, trim_space};
use crate::token::Kind;

/// Removes @param, @return and @var that say no more than the native type.
#[derive(Clone, Default)]
pub struct NoSuperfluousPhpdocTags {
    allow_mixed: bool,
    allow_unused_params: bool,
    remove_inheritdoc: bool,
    /// Keeps a @param named in a comment of the signature.
    allow_hidden_params: bool,
}

impl Fixer for NoSuperfluousPhpdocTags {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/NoSuperfluousPhpdocTagsFixer.php")
    }

    fn priority(&self) -> i32 {
        6
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        let flag = |key: &str| options.get(key).and_then(Value::as_bool);
        if let Some(v) = flag("allow_mixed") {
            configured.allow_mixed = v;
        }
        if let Some(v) = flag("allow_unused_params") {
            configured.allow_unused_params = v;
        }
        if let Some(v) = flag("remove_inheritdoc") {
            configured.remove_inheritdoc = v;
        }
        if let Some(v) = flag("allow_hidden_params") {
            configured.allow_hidden_params = v;
        }
        Some(Box::new(configured))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::DocComment)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut names = Names {
            allow_mixed: self.allow_mixed,
            ..Names::default()
        };
        let mut class_end = None;
        for i in 0..s.len() {
            if class_end == Some(i) {
                names.class = None;
                class_end = None;
            }
            if s.is_keyword(Some(i), b"namespace") {
                if !s.is_punct(s.next_meaningful(i), b"\\") {
                    names.enter_namespace(s, i);
                }
            } else if s.is_keyword(Some(i), b"use") {
                if class_end.is_none() {
                    names.add_imports(s, i);
                }
            } else if s.is_class_like(i) {
                if let Some((name, end)) = class_at(s, i) {
                    // PHP-CS-Fixer keeps the "self" of a trait
                    names.class = (!s.is_keyword(Some(i), b"trait")).then_some(name);
                    class_end = Some(end);
                }
            } else if s.kind(i) == Kind::DocComment
                && let Some(mut doc) = Docblock::parse(&s.at(i).value)
            {
                let Some((documented, modifiers)) = documented_at(s, i) else {
                    continue;
                };
                let mut doc_changed = self.remove_inheritdoc && remove_inheritdoc(&mut doc);
                let mut is_empty = false;
                if self.remove_tags(&mut doc, &documented, &modifiers, &names) {
                    doc_changed = true;
                    is_empty = doc.is_single_line() && doc.lines.is_empty();
                }
                if !doc_changed {
                    continue;
                }
                let v = if is_empty {
                    b"/**  */".to_vec()
                } else {
                    doc.render()
                };
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

/// What the doc comment stands before, with native types, empty for none.
enum Documented {
    Function {
        params: HashMap<Vec<u8>, Vec<u8>>,
        /// "$name"s in comments of the signature.
        hidden: Vec<Vec<u8>>,
        returns: Vec<u8>,
    },
    Property(Vec<u8>),
    Class,
}

/// What class names mean. All names are lowercase.
#[derive(Default)]
struct Names {
    namespace: Vec<u8>,
    imports: HashMap<Vec<u8>, Vec<u8>>,
    class: Option<Vec<u8>>,
    allow_mixed: bool,
}

impl Names {
    fn enter_namespace(&mut self, s: &Stream, i: usize) {
        self.imports.clear();
        self.namespace = s.tokens()[i + 1..]
            .iter()
            .filter(|t| t.kind != Kind::Whitespace)
            .take_while(|t| t.kind == Kind::Ident || t.is(Kind::Punct, b"\\"))
            .flat_map(|t| t.value.to_ascii_lowercase())
            .collect();
    }

    /// Adds the classes of "use A, B as C;" at i, which is no group.
    fn add_imports(&mut self, s: &Stream, i: usize) {
        let first = s.next_non_whitespace(i);
        if s.is_punct(first, b"(") || s.is_any_keyword(first, &[b"function", b"const"]) {
            return;
        }
        let (mut full, mut short) = (Vec::new(), Vec::new());
        let mut has_alias = false;
        for t in &s.tokens()[i + 1..] {
            match t.value.as_slice() {
                _ if t.kind == Kind::Whitespace => {}
                _ if t.kind == Kind::Ident => {
                    short = t.value.to_ascii_lowercase();
                    if !has_alias {
                        full.extend_from_slice(&short);
                    }
                }
                b"\\" => full.push(b'\\'),
                b"," | b";" => {
                    let full = std::mem::take(&mut full);
                    let full = full.strip_prefix(b"\\").unwrap_or(&full).to_vec();
                    self.imports.insert(std::mem::take(&mut short), full);
                    has_alias = false;
                    if t.value == b";" {
                        return;
                    }
                }
                v if v.eq_ignore_ascii_case(b"as") => has_alias = true,
                _ => return,
            }
        }
    }

    /// The type in a form that is the same for types that mean the same.
    fn normalize(&self, ty: &[u8]) -> Vec<Vec<u8>> {
        let ty = trim_space(ty);
        let union = ty.strip_prefix(b"?").unwrap_or(ty);
        let mut members: Vec<Vec<u8>> = union
            .split(|c| matches!(c, b'|' | b'&'))
            .filter(|member| !member.is_empty())
            .map(|member| self.full_name(member))
            .collect();
        if ty.starts_with(b"?") {
            members.push(b"null".to_vec());
        }
        members.sort();
        members
    }

    fn full_name(&self, ty: &[u8]) -> Vec<u8> {
        let name = match &self.class {
            Some(class) if ty == b"self" => class.clone(),
            _ => ty.to_ascii_lowercase(),
        };
        if let Some(full) = self.imports.get(&name) {
            return full.clone();
        }
        if let Some(full) = name.strip_prefix(b"\\") {
            return full.to_vec();
        }
        if self.namespace.is_empty() || is_reserved_type(&name) {
            return name;
        }
        [self.namespace.as_slice(), b"\\", &name].concat()
    }

    /// The phpdoc type says no more than the native one.
    fn is_superfluous(&self, ty: &[u8], native: &[u8]) -> bool {
        if ty.is_empty() {
            return true;
        }
        let union = ty.strip_prefix(b"?").unwrap_or(ty);
        let lacks_member = union
            .split(|c| matches!(c, b'|' | b'&'))
            .any(<[u8]>::is_empty);
        if lacks_member || ty.iter().any(|c| matches!(c, b'<' | b'{' | b'(')) {
            return false;
        }
        if native.is_empty() {
            return !self.allow_mixed && self.normalize(ty) == [b"mixed".to_vec()];
        }
        let native = self.normalize(native);
        self.normalize(ty) == native || self.normalize(&[ty, b"|null"].concat()) == native
    }
}

/// The lowercase name of the class-like at i, and the end of its body.
fn class_at(s: &Stream, i: usize) -> Option<(Vec<u8>, usize)> {
    if s.is_punct(s.prev_non_whitespace(i), b"::") {
        return None;
    }
    let name = s
        .next_non_whitespace(i)
        .filter(|&name| s.kind(name) == Kind::Ident)?;
    let open = s
        .next_punct(name, &[b"{", b";"])
        .filter(|&open| s.is_punct(Some(open), b"{"))?;
    Some((
        s.at(name).value.to_ascii_lowercase(),
        s.match_forward(open)?,
    ))
}

/// The documented element and the tags that its modifiers make superfluous.
fn documented_at(s: &Stream, doc: usize) -> Option<(Documented, Vec<&'static [u8]>)> {
    let mut modifiers: Vec<&'static [u8]> = Vec::new();
    let mut i = doc + 1;
    while i < s.len() {
        let at = Some(i);
        let element = match s.kind(i) {
            Kind::Whitespace | Kind::Comment | Kind::DocComment => {
                i += 1;
                continue;
            }
            Kind::AttributeStart => {
                i = s.attribute_end(i)? + 1;
                continue;
            }
            _ if s.is_class_like(i) => Some(Documented::Class),
            Kind::Keyword if s.is_any_keyword(at, &[b"function", b"fn"]) => signature(s, i),
            Kind::Keyword if s.is_any_keyword(at, &[b"const", b"var"]) => None,
            Kind::Keyword
                if s.is_property_modifier(i) || s.is_any_keyword(at, &[b"final", b"abstract"]) =>
            {
                let is_visibility = s.is_any_keyword(at, &[b"public", b"protected", b"private"]);
                if is_visibility && is_constructor_parameter(s, i) {
                    return None;
                }
                if s.is_keyword(at, b"final") {
                    modifiers.push(b"final");
                } else if s.is_keyword(at, b"abstract") {
                    modifiers.push(b"abstract");
                }
                i += 1;
                continue;
            }
            Kind::Keyword | Kind::Ident | Kind::Punct | Kind::Variable => property(s, i),
            _ => None,
        };
        return element.map(|element| (element, modifiers));
    }
    None
}

fn is_constructor_parameter(s: &Stream, i: usize) -> bool {
    s.enclosing_parameter_list(i)
        .and_then(|open| s.prev_meaningful(open))
        .is_some_and(|name| s.at(name).value.eq_ignore_ascii_case(b"__construct"))
}

fn property(s: &Stream, start: usize) -> Option<Documented> {
    let mut ty = Vec::new();
    for i in start..s.len() {
        match s.kind(i) {
            Kind::Whitespace | Kind::Comment => {}
            Kind::Variable => return Some(Documented::Property(ty)),
            Kind::Ident => ty.extend_from_slice(&s.at(i).value),
            _ if s.is_keyword(Some(i), b"array")
                || s.is_any_punct(Some(i), &[b"?", b"|", b"&", b"\\"]) =>
            {
                ty.extend_from_slice(&s.at(i).value);
            }
            _ => return None,
        }
    }
    None
}

fn signature(s: &Stream, function: usize) -> Option<Documented> {
    let mut open = s.next_meaningful(function)?;
    while s.kind(open) != Kind::Punct {
        open = s.next_meaningful(open)?;
    }
    if s.is_punct(Some(open), b"&") {
        open = s.next_meaningful(open)?;
    }
    if !s.is_punct(Some(open), b"(") {
        return None;
    }
    let close = s.match_forward(open)?;
    let colon = s
        .next_meaningful(close)
        .filter(|&colon| s.is_punct(Some(colon), b":"));
    let mut returns = Vec::new();
    if let Some(colon) = colon {
        let end = s.next_punct(colon, &[b"{", b";", b"=>"]).unwrap_or(s.len());
        let tokens = s.tokens()[colon + 1..end].iter();
        returns = tokens
            .filter(|t| !t.is_trivia())
            .flat_map(|t| t.value.to_vec())
            .collect();
    }
    Some(Documented::Function {
        params: parameters(s, open, close),
        hidden: hidden_parameters(s, open, close),
        returns,
    })
}

/// The native type of each parameter by its name.
fn parameters(s: &Stream, open: usize, close: usize) -> HashMap<Vec<u8>, Vec<u8>> {
    let mut params = HashMap::new();
    let (mut ty, mut name) = (Vec::new(), None);
    let mut has_default = false;
    let mut i = open + 1;
    while i < close {
        let at = Some(i);
        let t = s.at(i);
        if let Some(end) = s.attribute_end(i) {
            i = end;
        } else if s.is_punct(at, b",") {
            if let Some(name) = name.take() {
                params.insert(name, std::mem::take(&mut ty));
            }
            ty.clear();
            has_default = false;
        } else if s.is_any_punct(at, &[b"(", b"[", b"{"]) {
            i = s.match_forward(i).unwrap_or(close);
        } else if s.is_punct(at, b"=") {
            has_default = true;
            // a type with a default of null is nullable, also when it says so itself
            let is_null = s
                .next_meaningful(i)
                .is_some_and(|value| s.at(value).value.eq_ignore_ascii_case(b"null"));
            if is_null && !ty.starts_with(b"?") && ty.iter().any(|&c| c != b'&') {
                ty.extend_from_slice(b"|null");
            }
        } else if has_default {
            // part of the default value
        } else if t.kind == Kind::Variable {
            name = Some(t.value.to_vec());
        } else if t.kind == Kind::Ident
            || s.is_any_punct(at, &[b"?", b"|", b"&", b"\\"])
            || (t.kind == Kind::Keyword
                && (!s.is_property_modifier(i) || s.is_any_keyword(at, &[b"static", b"var"])))
        {
            ty.extend_from_slice(&t.value);
        }
        i += 1;
    }
    if let Some(name) = name {
        params.insert(name, ty);
    }
    params
}

/// The "$name"s in comments of the parameter list, outside attributes.
fn hidden_parameters(s: &Stream, open: usize, close: usize) -> Vec<Vec<u8>> {
    let mut hidden = Vec::new();
    let mut i = open + 1;
    while i < close {
        if let Some(end) = s.attribute_end(i) {
            i = end + 1;
            continue;
        }
        if matches!(s.kind(i), Kind::Comment | Kind::DocComment) {
            let v = &s.at(i).value;
            let mut k = 0;
            while k < v.len() {
                let is_start = |c: u8| c == b'_' || c.is_ascii_alphabetic();
                if v[k] == b'$' && v.get(k + 1).is_some_and(|&c| is_start(c)) {
                    let end = k
                        + 1
                        + v[k + 1..]
                            .iter()
                            .take_while(|&&c| c == b'_' || c.is_ascii_alphanumeric())
                            .count();
                    hidden.push(v[k..end].to_vec());
                    k = end;
                } else {
                    k += 1;
                }
            }
        }
        i += 1;
    }
    hidden
}

/// Blanks "{@inheritdoc}" lines that only tags or the ends of the comment surround.
fn remove_inheritdoc(doc: &mut Docblock) -> bool {
    let texts: Vec<String> = doc
        .lines
        .iter()
        .map(|line| String::from_utf8_lossy(&line.content).trim().to_string())
        .collect();
    let bounded = |i: usize, back: bool| {
        let mut others: Box<dyn Iterator<Item = &String>> = if back {
            Box::new(texts[..i].iter().rev())
        } else {
            Box::new(texts[i + 1..].iter())
        };
        others.find(|text| !text.is_empty()).is_none_or(|text| {
            // PHP-CS-Fixer wants a tag before it, and a tag that starts the line after it
            if back {
                text[..text.len() - 1].contains('@')
            } else {
                text.starts_with('@')
            }
        })
    };
    let drops: Vec<bool> = (0..texts.len())
        .map(|i| is_inheritdoc(&texts[i]) && bounded(i, true) && bounded(i, false))
        .collect();
    if !drops.contains(&true) {
        return false;
    }
    // PHP-CS-Fixer takes the tag out and leaves its line blank
    for (line, drop) in doc.lines.iter_mut().zip(drops) {
        if drop {
            line.content.clear();
        }
    }
    true
}

/// {@inheritdoc}, also without braces and as inheritdocs.
fn is_inheritdoc(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let text = lower.strip_prefix('{').unwrap_or(&lower);
    let text = text.strip_suffix('}').unwrap_or(text);
    matches!(text, "@inheritdoc" | "@inheritdocs")
}

impl NoSuperfluousPhpdocTags {
    fn remove_tags(
        &self,
        doc: &mut Docblock,
        documented: &Documented,
        modifiers: &[&[u8]],
        names: &Names,
    ) -> bool {
        let mut keeps: Vec<bool> = (0..doc.lines.len())
            .map(|i| {
                !self.is_superfluous(&doc.lines[i].content, documented, names)
                    || has_continuation(doc, i)
            })
            .collect();
        for (start, end) in self.unused_params(doc, documented) {
            keeps[start..=end].fill(false);
        }
        if !modifiers.is_empty() && !matches!(documented, Documented::Property(_)) {
            let raws: Vec<Vec<u8>> = (0..doc.lines.len())
                .filter_map(|i| doc.raw_line(i))
                .collect();
            for annotation in annotations(&raws) {
                if modifiers.contains(&tag_of(&raws[annotation.start])) {
                    keeps[annotation.start..=annotation.end].fill(false);
                }
            }
        }
        let mut keeps = keeps.into_iter();
        let count = doc.lines.len();
        doc.lines.retain(|_| keeps.next().unwrap_or(true));
        doc.lines.len() != count
    }
}

impl NoSuperfluousPhpdocTags {
    /// The line spans of @param annotations whose variable the signature lacks;
    /// PHP-CS-Fixer drops them with their description.
    fn unused_params(&self, doc: &Docblock, documented: &Documented) -> Vec<(usize, usize)> {
        let Documented::Function { params, hidden, .. } = documented else {
            return Vec::new();
        };
        if self.allow_unused_params {
            return Vec::new();
        }
        let raws: Vec<Vec<u8>> = (0..doc.lines.len())
            .filter_map(|i| doc.raw_line(i))
            .collect();
        annotations(&raws)
            .into_iter()
            .filter(|annotation| {
                let line = &raws[annotation.start];
                let Some(name) = param_variable(line) else {
                    return false;
                };
                !params.contains_key(name)
                    && !(self.allow_hidden_params && hidden.iter().any(|h| h == name))
            })
            .map(|annotation| (annotation.start, annotation.end))
            .collect()
    }
}

/// Annotation::getVariableName of a @param line.
fn param_variable(line: &[u8]) -> Option<&[u8]> {
    if tag_of(line) != b"param" {
        return None;
    }
    let at = line.iter().position(|&c| c == b'@')?;
    let mut i = skip_space(line, at + b"@param".len())?;
    if let Some((_, end)) = types_range(line, b"param") {
        i = skip(line, end, is_space);
    }
    if line.get(i) == Some(&b'&') {
        i = skip(line, i + 1, is_space);
    }
    if line[i..].starts_with(b"...") {
        i = skip(line, i + 3, is_space);
    }
    variable_end(line, i).map(|end| &line[i..end])
}

/// Text follows the tag at line i, also after one blank line.
fn has_continuation(doc: &Docblock, i: usize) -> bool {
    let is_blank = |line: &Vec<u8>| !has_tag(line) && !has_text(line);
    let mut next = doc.raw_line(i + 1);
    if next.as_ref().is_some_and(is_blank) {
        next = doc.raw_line(i + 2);
    }
    next.is_some_and(|line| !has_tag(&line) && has_text(&line))
}

impl NoSuperfluousPhpdocTags {
    fn is_superfluous(&self, line: &[u8], documented: &Documented, names: &Names) -> bool {
        let start = skip(line, 0, |c| c == b' ');
        let tag_end = skip(line, start, |c| !is_space(c));
        let tag = line[start..tag_end].to_ascii_lowercase();
        let text = &line[skip_space(line, tag_end).unwrap_or(line.len())..];
        match (tag.as_slice(), documented) {
            (b"@var", Documented::Property(native)) => {
                let ty = if starts_with_variable(text) {
                    b""
                } else {
                    first_word(text)
                };
                let rest = &text[ty.len()..];
                let at = skip(rest, 0, is_space);
                let rest = match variable_end(rest, at) {
                    Some(end) if rest.get(end).is_none_or(|&c| is_space(c)) => &rest[end..],
                    _ => rest,
                };
                trim_space(rest).is_empty() && names.is_superfluous(ty, native)
            }
            (b"@param", Documented::Function { params, hidden, .. }) => {
                self.is_superfluous_param(text, params, hidden, names)
            }
            (b"@return", Documented::Function { returns, .. }) => {
                let ty = first_word(text);
                trim_space(&text[ty.len()..]).is_empty() && names.is_superfluous(ty, returns)
            }
            _ => false,
        }
    }

    fn is_superfluous_param(
        &self,
        text: &[u8],
        params: &HashMap<Vec<u8>, Vec<u8>>,
        hidden: &[Vec<u8>],
        names: &Names,
    ) -> bool {
        if trim_space(text).is_empty() {
            return true;
        }
        let ty = first_word(text);
        let typed = skip_space(text, ty.len()).and_then(|at| Some((at, parameter_end(text, at)?)));
        let (ty, (start, end)) = match typed {
            Some(name) => (ty, name),
            None => {
                let Some(end) = parameter_end(text, 0)
                    .filter(|&end| text.get(end).is_none_or(|&c| is_space(c)))
                else {
                    return false;
                };
                // a lone "$this" is a type
                let ty = if is_own_type(&text[..end]) {
                    &text[..end]
                } else {
                    b""
                };
                (ty, (0, end))
            }
        };
        if !trim_space(&text[end..]).is_empty() {
            return false;
        }
        let dollar = skip(text, start, |c| c != b'$');
        let name = &text[dollar..end];
        match params.get(name) {
            Some(native) => names.is_superfluous(ty, native),
            None if self.allow_unused_params => false,
            None => !(self.allow_hidden_params && hidden.iter().any(|h| h == name)),
        }
    }
}

/// End of the "&...$name" at i.
fn parameter_end(v: &[u8], i: usize) -> Option<usize> {
    let mut at = i + usize::from(v.get(i) == Some(&b'&'));
    let dots = skip(v, at, |c| c == b'.');
    if dots - at > 3 {
        return None;
    }
    at = dots;
    variable_end(v, at).filter(|_| !v[at + 1].is_ascii_digit())
}

fn first_word(v: &[u8]) -> &[u8] {
    &v[..skip(v, 0, |c| !is_space(c))]
}

/// The text starts with a "$name" that is no type.
fn starts_with_variable(text: &[u8]) -> bool {
    text.starts_with(b"$") && !variable_end(text, 0).is_some_and(|end| is_own_type(&text[..end]))
}

fn is_own_type(v: &[u8]) -> bool {
    matches!(
        v.to_ascii_lowercase().as_slice(),
        b"$this" | b"$self" | b"$static"
    )
}
