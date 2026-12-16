use crate::calls::space;
use crate::docblock::Docblock;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::has_modifier;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Makes classes marked as internal final.
pub struct FinalInternalClass;

impl Fixer for FinalInternalClass {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/FinalInternalClassFixer.php")
    }

    fn priority(&self) -> i32 {
        67
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.is_keyword(Some(i), b"class")
                && !s.is_anonymous_class(i)
                && !has_modifier(s, i, b"final")
                && !has_modifier(s, i, b"abstract")
                && is_internal(s, i)
            {
                s.insert_slice_at(i, vec![Token::new(Kind::Keyword, b"final"), space()]);
                changed = true;
            }
        }
        changed
    }
}

/// Doctrine extends its entities.
pub(super) const EXCLUDED: &[&[u8]] = &[
    b"final",
    b"entity",
    b"orm\\entity",
    b"orm\\mapping\\entity",
    b"mapping\\entity",
    b"document",
    b"odm\\document",
];

fn is_internal(s: &Stream, class: usize) -> bool {
    let mut is_internal = false;
    let mut before = s.prev_non_whitespace(class);
    while let Some(i) = before {
        let mut start = i;
        let names = match s.kind(i) {
            Kind::AttributeEnd => {
                start = s.attribute_start_of(i).unwrap_or(i);
                attribute_names(s, start, i)
            }
            Kind::DocComment => tags(&s.at(i).value),
            Kind::Comment => Vec::new(),
            _ if s.is_keyword(before, b"readonly") => Vec::new(),
            _ => break,
        };
        // each comment or attribute decides for itself
        if names.iter().any(|name| EXCLUDED.contains(&&name[..])) {
            return false;
        }
        is_internal |= names.iter().any(|name| name == b"internal");
        before = s.prev_non_whitespace(start);
    }
    is_internal
}

/// All names in the attributes, in lower case.
pub(super) fn attribute_names(s: &Stream, start: usize, end: usize) -> Vec<Vec<u8>> {
    let tokens: Vec<&Token> = s.tokens()[start + 1..=end]
        .iter()
        .filter(|t| !t.is_trivia())
        .collect();
    tokens
        .split(|t| t.kind != Kind::Ident && !t.is(Kind::Punct, b"\\"))
        .map(|name| {
            name.iter()
                .flat_map(|t| t.value.to_ascii_lowercase())
                .collect()
        })
        .collect()
}

pub(super) fn tags(doc: &[u8]) -> Vec<Vec<u8>> {
    let lines = Docblock::parse(doc).map_or(Vec::new(), |doc| doc.lines);
    lines
        .iter()
        .filter_map(|line| {
            let is_blank = |c: &&u8| matches!(c, b' ' | b'\t');
            let start = line.content.iter().take_while(is_blank).count();
            let tag = line.content[start..].strip_prefix(b"@")?;
            let name = tag.iter().take_while(|c| !is_blank(c) && **c != b'(');
            Some(name.map(u8::to_ascii_lowercase).collect())
        })
        .collect()
}
