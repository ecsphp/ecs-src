use crate::calls::space;
use crate::docblock::Docblock;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::has_modifier;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Makes classes marked as internal final.
#[derive(Clone)]
pub struct FinalInternalClass {
    /// The tags and attributes that mark a class, in lower case; none for any.
    pub include: Vec<Vec<u8>>,
    /// Those that keep it as it is.
    pub exclude: Vec<Vec<u8>>,
    pub consider_absent_docblock_as_internal_class: bool,
    /// The deprecated annotation_include and annotation_exclude skip attributes.
    pub no_attributes: bool,
}

impl Default for FinalInternalClass {
    fn default() -> Self {
        FinalInternalClass {
            include: vec![b"internal".to_vec()],
            exclude: EXCLUDED.iter().map(|tag| tag.to_vec()).collect(),
            consider_absent_docblock_as_internal_class: false,
            no_attributes: false,
        }
    }
}

/// What a comment or an attribute says about its class.
#[derive(PartialEq)]
enum Decision {
    Abstain,
    Yes,
    No,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let tags = |key: &str| {
            let list = options.get(key)?.as_array()?;
            let tags = list.iter().filter_map(Value::as_str).map(|tag| {
                let tag = tag.strip_prefix('@').unwrap_or(tag);
                tag.to_lowercase().into_bytes()
            });
            Some(tags.collect::<Vec<_>>())
        };
        let mut f = self.clone();
        if let Some(include) = tags("annotation_include") {
            f.include = include;
            f.no_attributes = true;
        } else if let Some(include) = tags("include") {
            f.include = include;
        }
        if let Some(exclude) = tags("annotation_exclude") {
            f.exclude = exclude;
            f.no_attributes = true;
        } else if let Some(exclude) = tags("exclude") {
            f.exclude = exclude;
        }
        let absent = options.get("consider_absent_docblock_as_internal_class");
        if let Some(v) = absent.and_then(Value::as_bool) {
            f.consider_absent_docblock_as_internal_class = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if s.is_keyword(Some(i), b"class")
                && !s.is_anonymous_class(i)
                && !has_modifier(s, i, b"final")
                && !has_modifier(s, i, b"abstract")
                && self.is_internal(s, i)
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

impl FinalInternalClass {
    fn is_internal(&self, s: &Stream, class: usize) -> bool {
        // each comment or attribute decides for itself
        let mut decisions = Vec::new();
        let mut before = s.prev_non_whitespace(class);
        while let Some(i) = before {
            let mut start = i;
            match s.kind(i) {
                Kind::AttributeEnd if !self.no_attributes => {
                    let Some(open) = s.attribute_start_of(i) else {
                        break;
                    };
                    start = open;
                    decisions.push(self.decide(&attribute_names(s, start, i)));
                }
                Kind::DocComment if Docblock::parse(&s.at(i).value).is_none() => {
                    decisions.push(Decision::Abstain)
                }
                Kind::DocComment => decisions.push(self.decide(&tags(&s.at(i).value))),
                Kind::AttributeEnd | Kind::Comment => {}
                _ if s.is_keyword(before, b"readonly") => {}
                _ => break,
            }
            before = s.prev_non_whitespace(start);
        }
        if decisions.contains(&Decision::No) {
            return false;
        }
        decisions.contains(&Decision::Yes)
            || (decisions.is_empty() && self.consider_absent_docblock_as_internal_class)
    }

    fn decide(&self, names: &[Vec<u8>]) -> Decision {
        let names = || names.iter().filter(|name| !name.is_empty());
        if names().any(|name| self.exclude.contains(name)) {
            Decision::No
        } else if self.include.is_empty() || names().any(|name| self.include.contains(name)) {
            Decision::Yes
        } else {
            Decision::Abstain
        }
    }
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
            let is_blank = |c: &&u8| matches!(c, b' ' | b'\t' | b'\r');
            let start = line.content.iter().take_while(is_blank).count();
            let tag = line.content[start..].strip_prefix(b"@")?;
            let name = tag.iter().take_while(|c| !is_blank(c) && **c != b'(');
            Some(name.map(u8::to_ascii_lowercase).collect())
        })
        .collect()
}
