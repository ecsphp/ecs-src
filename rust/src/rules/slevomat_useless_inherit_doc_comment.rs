use crate::calls::relex;
use crate::doc_comments::{is_doc, remove_doc, texts};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::signatures::{is_type_keyword, parameters, return_hint};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes doc comments with only "@inheritDoc" where native types say the rest.
pub struct UselessInheritDocComment;

impl Fixer for UselessInheritDocComment {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\UselessInheritDocCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/UselessInheritDocCommentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let docs: Vec<usize> = (0..s.len())
            .filter(|&i| is_doc(s.at(i)) && only_inherits(&s.at(i).value) && is_useless(s, i))
            .collect();
        for &doc in &docs {
            remove_doc(s, doc);
        }
        if !docs.is_empty() {
            relex(s);
        }
        !docs.is_empty()
    }
}

/// "{@inheritDoc}" with a space after it does not count.
fn only_inherits(doc: &[u8]) -> bool {
    let mut texts = texts(doc);
    let (Some(text), None) = (texts.next(), texts.next()) else {
        return false;
    };
    let tag = text.trim_ascii_end();
    tag.eq_ignore_ascii_case(b"@inheritdoc")
        || tag.eq_ignore_ascii_case(b"{@inheritdoc}")
            && (text.len() == tag.len() || text[tag.len()..] == *b"\r")
}

fn is_useless(s: &Stream, doc: usize) -> bool {
    let mut i = doc + 1;
    while i < s.len() {
        if s.is_any_keyword(Some(i), &[b"function", b"fn"]) {
            let is_list = |hint: &[u8]| {
                hint.eq_ignore_ascii_case(b"array") || hint.eq_ignore_ascii_case(b"iterable")
            };
            return return_hint(s, i)
                .is_some_and(|hint| !is_list(hint.strip_prefix(b"?").unwrap_or(&hint)))
                && parameters(s, i)
                    .iter()
                    .all(|p| p.hint.as_ref().is_some_and(|hint| !is_list(hint)));
        }
        // a property or constant with a type, or a class
        if s.kind(i) == Kind::Ident || is_type_keyword(s, i) {
            return true;
        }
        i = s.attribute_end(i).unwrap_or(i) + 1;
    }
    false
}
