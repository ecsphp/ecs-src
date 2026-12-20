use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Sorts the members of union and intersection types, null first.
pub struct OrderedTypes;

impl Fixer for OrderedTypes {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\OrderedTypesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/OrderedTypesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.is_any_punct(Some(i), &[b"|", b"&"])
                && let Some((start, end)) = type_around(s, i)
            {
                changed |= sort_members(s, start, end, i);
                // PHP-CS-Fixer sorts a type once, at its first glue
                i = end;
            }
            i += 1;
        }
        changed
    }
}

/// First and last token of the declared type that the glue at i is in.
fn type_around(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let previous = s.prev_non_whitespace(i)?;
    let next = s.next_non_whitespace(i)?;
    let is_glue = s.is_type_name(previous)
        && (s.is_type_name(next) || s.is_any_punct(Some(next), &[b"?", b"\\"]));
    if !is_glue {
        return None;
    }
    let before = s.before_type(i)?;
    let mut last = i;
    let mut after = next;
    while s.is_type_part(after) {
        last = after;
        after = s.next_non_whitespace(after)?;
    }
    let mut first = s.next_non_whitespace(before)?;
    // "static" is a modifier in "private static null|int $a", but a type in "static|null"
    if s.is_keyword(Some(first), b"static")
        && let Some(after) = s
            .next_non_whitespace(first)
            .filter(|&n| s.is_type_name(n) || s.is_punct(Some(n), b"\\"))
    {
        first = after;
    }
    let is_declared = if s.is_punct(Some(before), b":") {
        // blink leaves return types that start with a keyword like static alone
        s.kind(first) != Kind::Keyword && s.is_return_type_colon(before)
    } else {
        s.kind(after) == Kind::Variable
            && (s.is_property_modifier(before)
                || (s.is_any_punct(Some(before), &[b"(", b","])
                    && s.enclosing_parameter_list(i).is_some()))
    };
    is_declared.then_some((first, last))
}

/// Leaves a type with both glues, "?", comments or line breaks alone.
fn sort_members(s: &mut Stream, start: usize, end: usize, glue: usize) -> bool {
    let glue = s.at(glue).clone();
    let mut members: Vec<(Vec<u8>, Vec<Token>)> = vec![Default::default()];
    for t in &s.tokens()[start..=end] {
        if t.is(Kind::Punct, &glue.value) {
            members.push(Default::default());
        } else if t.is_comment() || t.has_newline() || (t.kind == Kind::Punct && t.value != b"\\") {
            return false;
        } else if t.kind != Kind::Whitespace
            && let Some((name, tokens)) = members.last_mut()
        {
            name.extend(t.value.to_ascii_lowercase());
            tokens.push(t.clone());
        }
    }
    let key = |name: &[u8]| {
        let name = name.strip_prefix(b"\\").unwrap_or(name).to_vec();
        (name != b"null", name)
    };
    let mut sorted = members.clone();
    sorted.sort_by_key(|(name, _)| key(name));
    if sorted == members {
        return false;
    }
    let tokens: Vec<Vec<Token>> = sorted.into_iter().map(|(_, tokens)| tokens).collect();
    s.replace_range(start, end, tokens.join(&glue));
    true
}
