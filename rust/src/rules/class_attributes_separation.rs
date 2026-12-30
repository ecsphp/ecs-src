use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Separates the members of classes with one blank line, but not trait imports.
#[derive(Clone, Default)]
pub struct ClassAttributesSeparation {
    /// The elements option, element -> one, none or only_if_meta; None keeps the
    /// default. An element left out is not fixed.
    pub elements: Option<Vec<(String, String)>>,
}

impl ClassAttributesSeparation {
    fn spacing(&self, member: MemberKind) -> Option<&str> {
        let name = match member {
            MemberKind::Const => "const",
            MemberKind::Method => "method",
            MemberKind::Property => "property",
            MemberKind::PromotedProperty => "promoted_property",
            MemberKind::TraitImport => "trait_import",
            MemberKind::Case => "case",
        };
        match &self.elements {
            None => match member {
                MemberKind::PromotedProperty => None,
                MemberKind::TraitImport => Some("none"),
                _ => Some("one"),
            },
            Some(elements) => Self::element(elements, name),
        }
    }

    fn element<'a>(elements: &'a [(String, String)], name: &str) -> Option<&'a str> {
        elements
            .iter()
            .rev()
            .find(|(element, _)| element == name)
            .map(|(_, spacing)| spacing.as_str())
    }
}

impl Fixer for ClassAttributesSeparation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\ClassAttributesSeparationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/ClassAttributesSeparationFixer.php")
    }

    fn priority(&self) -> i32 {
        55
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(Value::Object(elements)) = options.get("elements") {
            let elements = elements
                .iter()
                .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())));
            f.elements = Some(elements.collect());
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut members = Vec::new();
        let mut i = 0;
        while i < s.len() {
            if is_class_keyword(s, i) {
                i = find_members(s, i, i, &mut members);
            }
            i += 1;
        }
        members.sort_by_key(|member| std::cmp::Reverse(member.at));
        // from the end, so that the indexes before stay valid; the members around
        // an anonymous class are separate groups
        for group in members.chunk_by(|a, b| a.class == b.class) {
            changed |= self.fix_group(s, group);
        }
        changed
    }
}

fn is_class_keyword(s: &Stream, i: usize) -> bool {
    s.is_class_like(i) && !s.is_any_punct(s.prev_meaningful(i), &[b"::", b"->", b"?->"])
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MemberKind {
    Const,
    Method,
    Property,
    PromotedProperty,
    TraitImport,
    Case,
}

/// The "const", "function", "use", "case" or variable at index at.
#[derive(Clone, Copy)]
struct Member {
    class: usize,
    at: usize,
    kind: MemberKind,
}

/// A member with its modifiers, and with the comments after it on its line.
#[derive(Clone, Copy)]
struct Bounds {
    kind: MemberKind,
    start: usize,
    end: usize,
}

/// Like TokensAnalyzer::findClassyElements(): adds the members of the class, that
/// are searched after from. Returns where its body ends.
fn find_members(s: &Stream, class: usize, from: usize, members: &mut Vec<Member>) -> usize {
    let mut braces = 0;
    let mut parentheses = 0;
    let mut i = from;
    while i + 1 < s.len() {
        i += 1;
        let at = Some(i);
        if s.is_keyword(at, b"class") && is_class_keyword(s, i) {
            let arguments = s
                .next_meaningful(i)
                .filter(|&open| s.is_punct(Some(open), b"("));
            i = match arguments {
                Some(open) => find_members_after_arguments(s, i, open, members),
                None => find_members(s, i, i, members),
            };
        } else if s.is_punct(at, b"(") {
            parentheses += 1;
        } else if s.is_punct(at, b")") {
            parentheses -= 1;
        } else if s.is_punct(at, b"{") {
            if s.is_block_open(i) {
                braces += 1;
            } else {
                i = s.match_forward(i).unwrap_or(i);
            }
        } else if s.is_punct(at, b"}") {
            braces -= 1;
            if braces == 0 {
                break;
            }
        } else if braces != 1 {
            continue;
        } else if s.kind(i) == Kind::AttributeStart {
            i = s.attribute_end(i).unwrap_or(i);
        } else if let Some(kind) = member_kind(s, i, parentheses) {
            members.push(Member { class, at: i, kind });
            if kind == MemberKind::Method {
                add_promoted_properties(s, class, i, members);
            }
        }
    }
    i
}

/// The members of "new class(...) {...}", and of the classes in its arguments.
fn find_members_after_arguments(
    s: &Stream,
    class: usize,
    open: usize,
    members: &mut Vec<Member>,
) -> usize {
    let mut depth = 1;
    let mut i = open + 1;
    while i < s.len() {
        if s.is_punct(Some(i), b"(") {
            depth += 1;
        } else if s.is_punct(Some(i), b")") {
            depth -= 1;
            if depth == 0 {
                return find_members(s, class, i, members);
            }
        } else if s.is_keyword(Some(i), b"class") && is_class_keyword(s, i) {
            i = find_members(s, i, i, members);
        }
        i += 1;
    }
    i
}

fn member_kind(s: &Stream, i: usize, parentheses: i32) -> Option<MemberKind> {
    if s.kind(i) == Kind::Variable {
        return (parentheses == 0).then_some(MemberKind::Property);
    }
    if s.kind(i) != Kind::Keyword {
        return None;
    }
    let is_call = s.is_punct(s.next_meaningful(i), b"(");
    match s.at(i).value.to_ascii_lowercase().as_slice() {
        b"function" if !is_call => Some(MemberKind::Method),
        b"const" => Some(MemberKind::Const),
        b"use" if !is_call => Some(MemberKind::TraitImport),
        b"case" => Some(MemberKind::Case),
        _ => None,
    }
}

fn add_promoted_properties(s: &Stream, class: usize, i: usize, members: &mut Vec<Member>) {
    let parameters = s
        .next_meaningful(i)
        .filter(|&name| s.at(name).value == b"__construct")
        .and_then(|name| s.next_meaningful(name))
        .and_then(|open| Some(open..s.match_forward(open)?));
    let Some(parameters) = parameters else {
        return;
    };
    let mut is_promoted = false;
    for j in parameters {
        if s.is_property_modifier(j) || s.is_keyword(Some(j), b"final") {
            is_promoted = true;
        } else if is_promoted && s.kind(j) == Kind::Variable {
            is_promoted = false;
            members.push(Member {
                class,
                at: j,
                kind: MemberKind::PromotedProperty,
            });
        }
    }
}

fn bounds(s: &Stream, open: usize, member: &Member) -> Option<Bounds> {
    let mut start = member.at;
    while start > open
        && let Some(prev) = s.prev_meaningful(start).filter(|&p| is_modifier(s, p))
    {
        start = prev;
    }
    Some(Bounds {
        kind: member.kind,
        start,
        end: member_end(s, member)?,
    })
}

/// A modifier or a part of the type.
fn is_modifier(s: &Stream, i: usize) -> bool {
    s.is_property_modifier(i)
        || s.is_any_keyword(Some(i), &[b"abstract", b"final"])
        || (s.is_type_part(i) && !s.is_keyword(Some(i), b"callable"))
        || s.is_intersection_group(i)
        || (s.is_punct(Some(i), b")")
            && s.match_backward(i)
                .is_some_and(|open| s.is_intersection_group(open)))
}

/// The ";" or "}" of the member, or the last comment after it on its line.
fn member_end(s: &Stream, member: &Member) -> Option<usize> {
    let find = |values: &[&[u8]]| {
        (member.at + 1..s.len()).find(|&i| {
            s.is_any_punct(Some(i), values) && (!s.is_punct(Some(i), b"{") || s.is_block_open(i))
        })
    };
    let body_end = || s.match_forward(find(&[b"{"])?);
    let mut end = match member.kind {
        MemberKind::Method if !s.is_keyword(Some(member.class), b"interface") => {
            if is_abstract(s, member.at) {
                find(&[b";"])?
            } else {
                body_end()?
            }
        }
        MemberKind::TraitImport => {
            let mut end = s.next_meaningful(member.at)?;
            while s.kind(end) == Kind::Ident || s.is_any_punct(Some(end), &[b"\\", b","]) {
                end = s.next_meaningful(end)?;
            }
            if s.is_punct(Some(end), b";") {
                end
            } else {
                body_end()?
            }
        }
        MemberKind::Property => {
            let end = (member.at + 1..s.len()).find(|&i| {
                s.is_punct(Some(i), b";")
                    || (s.is_punct(Some(i), b"{") && s.opens_property_hooks(i, false))
            })?;
            s.match_forward(end)
                .filter(|_| s.is_punct(Some(end), b"{"))
                .unwrap_or(end)
        }
        _ => find(&[b";", b"{"])?,
    };
    if (member.at + 1..end).any(|i| s.at(i).has_newline()) {
        return Some(end);
    }
    while end + 1 < s.len() && s.at(end + 1).is_trivia() && !s.at(end + 1).has_newline() {
        end += 1;
    }
    if s.kind(end) == Kind::Whitespace {
        end = s.prev_non_whitespace(end)?;
    }
    Some(end)
}

fn is_abstract(s: &Stream, function: usize) -> bool {
    let mut i = function;
    while let Some(prev) = s.prev_meaningful(i) {
        if s.is_keyword(Some(prev), b"abstract") {
            return true;
        }
        if !s.is_property_modifier(prev) && !s.is_keyword(Some(prev), b"final") {
            return false;
        }
        i = prev;
    }
    false
}

fn is_doc_or_attribute(s: &Stream, i: usize) -> bool {
    matches!(s.kind(i), Kind::DocComment | Kind::AttributeEnd)
}

impl ClassAttributesSeparation {
    /// Fixes the members of one class, the last one first.
    fn fix_group(&self, s: &mut Stream, group: &[Member]) -> bool {
        let open =
            (group[0].class..s.len()).find(|&i| s.is_punct(Some(i), b"{") && s.is_block_open(i));
        let Some((open, close)) = open.and_then(|open| Some((open, s.match_forward(open)?))) else {
            return false;
        };
        let members: Option<Vec<Bounds>> =
            group.iter().map(|member| bounds(s, open, member)).collect();
        let Some(members) = members else {
            return false;
        };
        let last = members[0];
        let mut changed = self.spacing(last.kind).is_some()
            && s.next_non_whitespace(last.end) == Some(close)
            && set_gap(s, last.end, close, 1);
        for (k, member) in members.iter().enumerate() {
            if let Some(spacing) = self.spacing(member.kind) {
                changed |= fix_gap_above(s, open, member, members.get(k + 1), spacing);
            }
        }
        changed
    }
}

/// Like ClassAttributesSeparationFixer::fixSpaceAboveClassElement().
fn fix_gap_above(
    s: &mut Stream,
    open: usize,
    member: &Bounds,
    previous: Option<&Bounds>,
    spacing: &str,
) -> bool {
    let Some(above) = s.prev_non_whitespace(member.start) else {
        return false;
    };
    let start = member.start;
    if above == open {
        return set_gap(s, above, start, 1);
    }
    let previous_end = previous.map_or(0, |previous| previous.end);
    if s.kind(above) == Kind::Comment && above != previous_end {
        let breaks_at =
            |i: usize| line_breaks(s, i, i + 1) * usize::from(s.kind(i) == Kind::Whitespace);
        let belongs_to_member =
            above + 1 == start || breaks_at(above - 1) > 0 || breaks_at(above + 1) > 0;
        if breaks_at(above + 1) > 1 || !belongs_to_member {
            return set_gap(s, above, start, 2);
        }
        let mut changed = set_gap(s, above, start, 1);
        let block = comment_block_start(s, above, previous_end);
        let Some(above) = s.prev_non_whitespace(block) else {
            return changed;
        };
        if above != open {
            changed |= set_gap(s, above, block, 2);
        } else if s.kind(above - 1) == Kind::Whitespace && s.at(above - 1).has_newline() {
            changed |= set_gap(s, above, block, 1);
        }
        return changed;
    }
    if is_doc_or_attribute(s, above) {
        let changed = set_gap(s, above, start, 1);
        let block = comment_block_start(s, above, previous_end);
        let Some(above) = s.prev_non_whitespace(block) else {
            return changed;
        };
        return set_gap(s, above, block, if above == open { 1 } else { 2 }) || changed;
    }
    let is_single = match spacing {
        "one" => false,
        "none" => previous.is_some_and(|previous| {
            previous.kind == member.kind
                && !s
                    .prev_non_whitespace(previous.start)
                    .is_some_and(|i| is_doc_or_attribute(s, i))
        }),
        _ => true,
    };
    set_gap(s, above, start, if is_single { 1 } else { 2 })
}

/// The first of the comments and attributes above a member, without a blank line
/// between them.
fn comment_block_start(s: &Stream, from: usize, previous_end: usize) -> usize {
    let mut start = from;
    let mut i = from;
    while i > previous_end {
        if let Some(attribute) = s.attribute_start_of(i) {
            start = attribute;
            i = attribute;
        } else if s.at(i).is_comment() {
            start = i;
        } else if s.kind(i) != Kind::Whitespace || line_breaks(s, i, i + 1) > 1 {
            break;
        }
        i -= 1;
    }
    start
}

fn line_breaks(s: &Stream, from: usize, to: usize) -> usize {
    let bytes = s.tokens()[from..to].iter().flat_map(|t| t.value.iter());
    bytes.filter(|&&c| c == b'\n').count()
}

/// Leaves count line breaks between the tokens at from and to.
fn set_gap(s: &mut Stream, from: usize, to: usize, count: usize) -> bool {
    let space = from + 1;
    let breaks = line_breaks(s, space, to);
    if space < to && breaks == count {
        return false;
    }
    if space == to || (breaks < count && s.kind(space) != Kind::Whitespace) {
        let missing = vec![b'\n'; count - breaks];
        s.insert_at(space, Token::new(Kind::Whitespace, missing));
        return true;
    }
    if breaks < count {
        let v = [vec![b'\n'; count - breaks], s.at(space).value.to_vec()].concat();
        s.set_value(space, v);
        return true;
    }
    space + 1 == to && set_line_breaks(s, space, count)
}

/// Adds line breaks to the space at i, or removes its first ones.
fn set_line_breaks(s: &mut Stream, i: usize, count: usize) -> bool {
    let v = &s.at(i).value;
    let breaks: Vec<usize> = (0..v.len()).filter(|&at| v[at] == b'\n').collect();
    if breaks.len() == count {
        return false;
    }
    let fixed = if breaks.len() < count {
        [vec![b'\n'; count - breaks.len()], v.to_vec()].concat()
    } else {
        let surplus = &breaks[..breaks.len() - count];
        let is_kept =
            |at: &usize| !surplus.contains(at) && !(v[*at] == b'\r' && surplus.contains(&(at + 1)));
        (0..v.len()).filter(is_kept).map(|at| v[at]).collect()
    };
    s.set_value(i, fixed);
    true
}
