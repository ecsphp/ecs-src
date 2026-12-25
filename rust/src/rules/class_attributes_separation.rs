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
    fn spacing(&self, member: Member) -> Option<&str> {
        let name = match member {
            Member::Const => "const",
            Member::Method => "method",
            Member::Property => "property",
            Member::TraitImport => "trait_import",
            Member::Case => "case",
        };
        match &self.elements {
            None => Some(if member == Member::TraitImport {
                "none"
            } else {
                "one"
            }),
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
        // from the end, as it adds and removes tokens
        for i in (0..s.len()).rev() {
            if !s.is_punct(Some(i), b"{")
                || !s.brace_owner(i).is_some_and(|owner| s.is_class_like(owner))
            {
                continue;
            }
            // PHP-CS-Fixer takes the first "{" after "class" for the body, which
            // is in the arguments of "new class(...)" when they have one
            let owner = s.brace_owner(i).unwrap_or(i);
            let is_misread = (owner..i).any(|j| is_block_open(s, j));
            if is_misread && php_misses_body(s, owner) {
                continue;
            }
            let starts = member_starts(s, i);
            if let Some(&last) = starts.last()
                && !is_misread
            {
                changed |= self.fix_gap_after_last(s, last);
            }
            // from the end, so that the other starts stay valid
            for (k, &start) in starts.iter().enumerate().rev() {
                let (start, is_fixed) = self.fix_gap_below_doc(s, start);
                changed |= is_fixed;
                if k > 0 {
                    changed |= self.fix_gap_between(s, starts[k - 1], start);
                } else if is_misread {
                    changed |= self.fix_gap_after_misread_open(s, i, start);
                }
            }
        }
        changed
    }
}

/// A "{" that is not the one of "$a->{$b}" or "${$a}".
fn is_block_open(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"{")
        && !s.prev_meaningful(i).is_some_and(|p| {
            s.at(p).is(Kind::Variable, b"$") || s.is_any_punct(Some(p), &[b"->", b"?->", b"::"])
        })
}

fn is_class_keyword(s: &Stream, i: usize) -> bool {
    s.is_class_like(i) && !s.is_any_punct(s.prev_meaningful(i), &[b"::", b"->", b"?->"])
}

/// PHP-CS-Fixer looks for the members of a class from its keyword to the "}" of
/// the first block. For a "new class(...)" that no other class is around, that
/// block is in the arguments, and the class has no members to separate.
fn php_misses_body(s: &Stream, class: usize) -> bool {
    let mut missed = Vec::new();
    let mut i = 0;
    while i < s.len() {
        if is_class_keyword(s, i) {
            i = class_scan_end(s, i, &mut missed);
        }
        i += 1;
    }
    missed.contains(&class)
}

/// Where the search from the keyword of a class ends.
fn class_scan_end(s: &Stream, class: usize, missed: &mut Vec<usize>) -> usize {
    let end = members_scan_end(s, class, missed);
    let arguments = s.next_meaningful(class).filter(|&k| s.is_punct(Some(k), b"("));
    if arguments
        .and_then(|open| s.match_forward(open))
        .is_some_and(|close| end < close)
    {
        missed.push(class);
    }
    end
}

/// Where the search for members after from ends. The arguments of a
/// "new class(...)" on the way are passed over, with the classes in them.
fn members_scan_end(s: &Stream, from: usize, missed: &mut Vec<usize>) -> usize {
    let mut depth = 0;
    let mut i = from + 1;
    while i < s.len() {
        if s.is_keyword(Some(i), b"class") && is_class_keyword(s, i) {
            let arguments = s.next_meaningful(i).filter(|&k| s.is_punct(Some(k), b"("));
            i = match arguments {
                Some(open) => arguments_scan_end(s, open, missed),
                None => members_scan_end(s, i, missed),
            };
        } else if s.is_punct(Some(i), b"{") {
            if is_block_open(s, i) {
                depth += 1;
            } else {
                i = s.match_forward(i).unwrap_or(i);
            }
        } else if s.is_punct(Some(i), b"}") {
            depth -= 1;
            if depth == 0 {
                break;
            }
        }
        i += 1;
    }
    i
}

fn arguments_scan_end(s: &Stream, open: usize, missed: &mut Vec<usize>) -> usize {
    let mut depth = 1;
    let mut i = open + 1;
    while i < s.len() {
        if s.is_punct(Some(i), b"(") {
            depth += 1;
        } else if s.is_punct(Some(i), b")") {
            depth -= 1;
            if depth == 0 {
                return members_scan_end(s, i, missed);
            }
        } else if s.is_keyword(Some(i), b"class") && is_class_keyword(s, i) {
            i = class_scan_end(s, i, missed);
        }
        i += 1;
    }
    i
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Member {
    Const,
    Method,
    Property,
    TraitImport,
    Case,
}

/// The first token of each member of the body opened at open.
fn member_starts(s: &Stream, open: usize) -> Vec<usize> {
    let mut starts = Vec::new();
    let Some(close) = s.match_forward(open) else {
        return starts;
    };
    let mut is_start = true;
    let mut i = open;
    while i + 1 < close {
        i += 1;
        if s.at(i).is_trivia() {
            continue;
        }
        if s.kind(i) == Kind::AttributeStart {
            i = s.attribute_end(i).unwrap_or(i);
            continue;
        }
        if is_start {
            starts.push(i);
            is_start = false;
        }
        if s.is_any_punct(Some(i), &[b"{", b"(", b"["]) {
            is_start = s.is_punct(Some(i), b"{");
            i = s.match_forward(i).unwrap_or(i);
        } else if s.is_punct(Some(i), b";") {
            is_start = true;
        }
    }
    starts
}

/// The ";" or "}" of the member.
fn member_end(s: &Stream, start: usize) -> Option<usize> {
    let mut i = start;
    while i < s.len() {
        let at = Some(i);
        if s.is_any_punct(at, &[b"(", b"["]) {
            i = s.match_forward(i)?;
        } else if s.is_punct(at, b"{") {
            return s.match_forward(i);
        } else if s.is_punct(at, b";") {
            return at;
        } else if s.is_punct(at, b"}") {
            return None;
        }
        i += 1;
    }
    None
}

fn member_kind(s: &Stream, start: usize) -> Option<Member> {
    let end = member_end(s, start)?;
    let mut i = start;
    while s.is_property_modifier(i) || s.is_any_keyword(Some(i), &[b"abstract", b"final"]) {
        i = s.next_non_whitespace(i)?;
    }
    let words: [(&[u8], Member); 4] = [
        (b"use", Member::TraitImport),
        (b"const", Member::Const),
        (b"function", Member::Method),
        (b"case", Member::Case),
    ];
    for (word, member) in words {
        if s.is_keyword(Some(i), word) {
            return Some(member);
        }
    }
    while i <= end {
        if s.kind(i) == Kind::Variable {
            return Some(Member::Property);
        }
        if s.is_any_punct(Some(i), &[b"(", b"[", b"{"]) {
            i = s.match_forward(i).unwrap_or(i);
        }
        i += 1;
    }
    None
}

fn has_doc_or_attribute_above(s: &Stream, start: usize) -> bool {
    s.prev_non_whitespace(start)
        .is_some_and(|p| matches!(s.kind(p), Kind::DocComment | Kind::AttributeEnd))
}

impl ClassAttributesSeparation {
    /// One line break between the member and a docblock or attribute right above it.
    fn fix_gap_below_doc(&self, s: &mut Stream, start: usize) -> (usize, bool) {
        if !has_doc_or_attribute_above(s, start)
            || member_kind(s, start)
                .and_then(|kind| self.spacing(kind))
                .is_none()
        {
            return (start, false);
        }
        if s.kind(start - 1) != Kind::Whitespace {
            s.insert_at(start, Token::new(Kind::Whitespace, b"\n"));
            return (start + 1, true);
        }
        (start, set_line_breaks(s, start - 1, 1))
    }

    fn fix_gap_between(&self, s: &mut Stream, previous: usize, start: usize) -> bool {
        let (Some(end), Some(kind)) = (member_end(s, previous), member_kind(s, start)) else {
            return false;
        };
        let Some(spacing) = self.spacing(kind) else {
            return false;
        };
        let space = with_trailing_comment(s, previous, end) + 1;
        if space >= start || s.kind(space) != Kind::Whitespace || !s.at(space).has_newline() {
            return false;
        }
        if space + 1 < start {
            return Self::is_attached(s, space + 1, start) && set_line_breaks(s, space, 2);
        }
        let line_breaks = match spacing {
            "one" => 2,
            "only_if_meta" => 1,
            _ if member_kind(s, previous) == Some(kind)
                && !has_doc_or_attribute_above(s, previous) =>
            {
                1
            }
            _ => 2,
        };
        set_line_breaks(s, space, line_breaks)
    }

    /// The first member of a body that PHP-CS-Fixer does not see open gets
    /// the gap it puts between two members.
    fn fix_gap_after_misread_open(&self, s: &mut Stream, open: usize, start: usize) -> bool {
        let Some(spacing) = member_kind(s, start).and_then(|kind| self.spacing(kind)) else {
            return false;
        };
        let line_breaks = match spacing {
            _ if has_doc_or_attribute_above(s, start) => 2,
            "one" => 2,
            "only_if_meta" => 1,
            _ => return false,
        };
        let space = open + 1;
        space < start
            && s.kind(space) == Kind::Whitespace
            && s.at(space).has_newline()
            && set_line_breaks(s, space, line_breaks)
    }

    /// Only comments and attributes are in from..member, without a blank line.
    fn is_attached(s: &Stream, from: usize, member: usize) -> bool {
        let mut i = from;
        while i < member {
            match s.kind(i) {
                Kind::AttributeStart => i = s.attribute_end(i).unwrap_or(i),
                Kind::Comment | Kind::DocComment => {}
                Kind::Whitespace => {
                    let breaks = s.at(i).value.iter().filter(|&&c| c == b'\n').count();
                    if breaks > 1 || (breaks == 0 && i + 1 == member) {
                        return false;
                    }
                }
                _ => return false,
            }
            i += 1;
        }
        true
    }

    /// One line break between the last member and the "}".
    fn fix_gap_after_last(&self, s: &mut Stream, start: usize) -> bool {
        let (Some(end), Some(kind)) = (member_end(s, start), member_kind(s, start)) else {
            return false;
        };
        if self.spacing(kind).is_none() {
            return false;
        }
        // a promoted property is the last element for PHP-CS-Fixer, which it skips
        // unless configured
        let targets_promoted = self
            .elements
            .as_ref()
            .is_some_and(|elements| Self::element(elements, "promoted_property").is_some());
        if kind == Member::Method && promotes_property(s, start, end) && !targets_promoted {
            return false;
        }
        let end = with_trailing_comment(s, start, end);
        let space = end + 1;
        space + 1 < s.len()
            && s.kind(space) == Kind::Whitespace
            && s.at(space).has_newline()
            && s.is_punct(Some(space + 1), b"}")
            && set_line_breaks(s, space, 1)
    }
}

/// A member on one line ends with the comment after it on that line.
fn with_trailing_comment(s: &Stream, start: usize, mut end: usize) -> usize {
    if (start + 1..end).any(|i| s.at(i).has_newline()) {
        return end;
    }
    while end + 1 < s.len()
        && (s.is_inline_space(end + 1)
            || (s.kind(end + 1) == Kind::Comment && !s.at(end + 1).has_newline()))
    {
        end += 1;
    }
    if s.kind(end) == Kind::Whitespace {
        end -= 1;
    }
    end
}

fn promotes_property(s: &Stream, start: usize, end: usize) -> bool {
    let function = (start..end).find(|&i| s.is_keyword(Some(i), b"function"));
    let parameters = function
        .and_then(|f| s.next_non_whitespace(f))
        .filter(|&name| s.at(name).value == b"__construct")
        .and_then(|name| s.next_non_whitespace(name))
        .and_then(|open| Some((open, s.match_forward(open)?)));
    parameters.is_some_and(|(open, close)| {
        (open..close).any(|i| {
            s.is_property_modifier(i) || s.is_any_keyword(Some(i), &[b"final", b"abstract"])
        })
    })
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
