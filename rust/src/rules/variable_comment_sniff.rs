use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_comments::{suggest_types, type_len};
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::stream::Stream;
use crate::token::Kind;

/// Writes the types in the @var of a property the long way: "int" becomes "integer".
pub struct VariableCommentSniff;

impl Fixer for VariableCommentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\VariableCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Commenting/VariableCommentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(s, is_property, fix_type)
    }
}

fn is_property(f: &PhpcsFile, i: usize) -> bool {
    let open = f.toks[i].outer.filter(|&open| f.is(open, b"{"));
    let owner = open.and_then(|open| f.brace_owner(open));
    f.kind(i) == Kind::Variable && owner.is_some_and(|owner| f.is_class_like(owner))
}

fn fix_type(f: &PhpcsFixer, i: usize) {
    let Some(doc) = doc_comment(f, i) else {
        return;
    };
    let is_var = |&j: &usize| f.doc(j) == Some(DocPart::Tag) && f.orig(j) == b"@var";
    let Some(text) = (doc..i).find(is_var).map(|tag| tag + 2) else {
        return;
    };
    if f.doc(text) != Some(DocPart::Text) || f.line(text) != f.line(text - 2) {
        return;
    }
    let (types, rest) = f.orig(text).split_at(type_len(f.orig(text), false));
    let suggested = suggest_types(types);
    if suggested != types {
        let rest = if rest.starts_with(b" ") { rest } else { b"" };
        f.replace(text, [&suggested, rest].concat());
    }
}

/// The start of the doc comment of the property at i.
fn doc_comment(f: &PhpcsFile, i: usize) -> Option<usize> {
    let mut j = i;
    while j > 0 {
        j -= 1;
        match f.kind(j) {
            Kind::Whitespace | Kind::Ident => {}
            Kind::DocComment => return Some(f.doc_opener(j)),
            Kind::AttributeEnd => j = f.partner(j)?,
            Kind::Punct if f.is_any(j, &[b"?", b"|", b"&", b"(", b")", b"\\"]) => {}
            Kind::Keyword if is_modifier_or_type(f, j) => {}
            _ => return None,
        }
    }
    None
}

fn is_modifier_or_type(f: &PhpcsFile, i: usize) -> bool {
    f.is_any_keyword(
        i,
        &[
            b"public",
            b"private",
            b"protected",
            b"var",
            b"static",
            b"readonly",
            b"final",
            b"abstract",
            b"array",
        ],
    )
}
