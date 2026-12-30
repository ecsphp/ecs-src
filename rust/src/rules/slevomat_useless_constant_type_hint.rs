use std::ops::Range;

use crate::calls::relex;
use crate::doc_comments::{doc_before, has_description, remove_doc, text_end};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::line_end;
use crate::phpdoc_parser::tags;
use crate::stream::Stream;

/// Removes "@var" from the doc comments of constants.
pub struct UselessConstantTypeHint;

impl Fixer for UselessConstantTypeHint {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\TypeHints\UselessConstantTypeHintSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/TypeHints/UselessConstantTypeHintSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// Only a file with a constant.
    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"const")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut docs: Vec<usize> = (0..s.len())
            .filter(|&i| s.is_keyword(Some(i), b"const"))
            .filter_map(|i| doc_before(s, i))
            .collect();
        docs.dedup();
        let mut changed = false;
        for doc in docs {
            while let Some(line) = useless_lines(&s.at(doc).value, line_end(s)) {
                changed = true;
                let Some(line) = line else {
                    remove_doc(s, doc);
                    break;
                };
                let v = &s.at(doc).value;
                let v = [&v[..line.start], &v[line.end..]].concat();
                s.set_value(doc, v);
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The lines of the first "@var", or None when the comment has no description and no other "@var".
#[allow(clippy::option_option)]
fn useless_lines(doc: &[u8], eol: &[u8]) -> Option<Option<Range<usize>>> {
    let tags = tags(doc)?;
    let mut vars = tags.iter().filter(|tag| doc[tag.name.clone()] == *b"@var");
    let var = vars.next()?;
    // as in the sniff, other tags go with the comment
    if vars.next().is_none() && !has_description(doc) {
        return Some(None);
    }
    let mut start = doc[..var.name.start].iter().rposition(|&c| c == b'\n')?;
    if eol == b"\r\n" && doc[..start].ends_with(b"\r") {
        start -= 1;
    }
    let end = text_end(doc, var);
    let blanks = doc[end..].iter().take_while(|c| matches!(c, b' ' | b'\t'));
    Some(Some(start..end + blanks.count()))
}
