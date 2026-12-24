use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpdoc_parser::tags;
use crate::sniff_properties;
use crate::stream::Stream;
use crate::token::Kind;
use crate::with_options::with_options;

/// "/* @var $a int */" -> "/** @var int $a */"
pub struct InlineDocCommentDeclaration;

impl Fixer for InlineDocCommentDeclaration {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\InlineDocCommentDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/InlineDocCommentDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// "allowDocCommentAboveReturn": a doc comment above a return keeps
    /// its "@var $a int".
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let above_return = sniff_properties::bool(options, "allowDocCommentAboveReturn", false);
        with_options(
            InlineDocCommentDeclaration,
            above_return,
            |&above_return, s| fix_with(above_return, s),
        )
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(false, s)
    }
}

fn fix_with(above_return: bool, s: &mut Stream) -> bool {
    let mut changed = false;
    for i in 0..s.len() {
        let v = &s.at(i).value;
        if !matches!(s.kind(i), Kind::Comment | Kind::DocComment)
            || !v.windows(4).any(|part| part == b"@var")
            || documents_member(s, i)
        {
            continue;
        }
        let mut fixed = v.to_vec();
        if s.kind(i) == Kind::Comment {
            let Some(opened) = as_doc_comment(v) else {
                continue;
            };
            fixed = opened;
        }
        let next = s.next_meaningful(i);
        let is_kept = above_return && (next.is_none() || s.is_keyword(next, b"return"));
        while !is_kept && let Some(swapped) = with_type_first(&fixed) {
            fixed = swapped;
        }
        if fixed != *v {
            s.set(i, crate::token::Token::new(Kind::DocComment, fixed));
            changed = true;
        }
    }
    changed
}

/// A constant, a property or a method follows, after its attributes.
fn documents_member(s: &Stream, i: usize) -> bool {
    const WORDS: &[&[u8]] = &[
        b"public",
        b"protected",
        b"private",
        b"public(set)",
        b"protected(set)",
        b"private(set)",
        b"readonly",
        b"final",
        b"const",
    ];
    let mut next = s.next_meaningful(i);
    while let Some(end) = next.and_then(|n| s.attribute_end(n)) {
        next = s.next_meaningful(end);
    }
    if s.is_keyword(next, b"static") {
        next = next.and_then(|n| s.next_meaningful(n));
        if next.is_some_and(|n| s.kind(n) == Kind::Variable && s.in_class_like_body(n)) {
            return true;
        }
        return s.is_any_keyword(next, &WORDS[..7]);
    }
    s.is_any_keyword(next, WORDS)
}

/// "/* @var" -> "/** @var", when the tag is on the first line
fn as_doc_comment(v: &[u8]) -> Option<Vec<u8>> {
    let text = v.strip_prefix(b"/*")?;
    let tag = text.iter().position(|c| !c.is_ascii_whitespace())?;
    if text[..tag].contains(&b'\n') {
        return None;
    }
    let after = text[tag..].strip_prefix(b"@var")?;
    after
        .first()?
        .is_ascii_whitespace()
        .then(|| [b"/**", text].concat())
}

/// The first "@var $a int" as "@var int $a".
fn with_type_first(doc: &[u8]) -> Option<Vec<u8>> {
    tags(doc)?.into_iter().find_map(|tag| {
        if &doc[tag.name.clone()] != b"@var" || tag.is_valid && tag.variable.is_some() {
            return None;
        }
        let text = &doc[tag.name.end..];
        let end = text.iter().position(|&c| matches!(c, b'\r' | b'\n'));
        let text = &text[..end.unwrap_or(text.len())];
        let text = text.strip_suffix(b"*/").unwrap_or(text);
        let mut words = text
            .split(u8::is_ascii_whitespace)
            .filter(|word| !word.is_empty());
        let (variable, value) = (words.next()?, words.next()?);
        let is_word = |c: &u8| c.is_ascii_alphanumeric() || *c == b'_';
        let is_variable =
            variable.len() > 1 && variable[0] == b'$' && variable[1..].iter().all(is_word);
        let goes_on = tag.end > tag.name.end + text.len();
        if !is_variable || words.next().is_some() || goes_on {
            return None;
        }
        let swapped = [&b" "[..], value, b" ", variable, b" "].concat();
        let rest = &doc[tag.name.end + text.len()..];
        Some([&doc[..tag.name.end], &swapped, rest].concat())
    })
}
