use crate::fixer::{Fixer, SOURCE_BASE};
use crate::phpunit::{annotate_class, doc_comment_place};
use crate::stream::Stream;
use crate::token::Kind;

/// Marks classes, interfaces, traits and enums as "@no-named-arguments".
pub struct PhpdocTagNoNamedArguments;

impl Fixer for PhpdocTagNoNamedArguments {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocTagNoNamedArgumentsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocTagNoNamedArgumentsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for class in (1..s.len()).rev() {
            let is_anonymous = s.is_keyword(s.prev_meaningful(class), b"new");
            if !s.is_class_like(class) || is_anonymous {
                continue;
            }
            let before = s.len();
            changed |= annotate_class(s, class, TAG, &[TAG], &[]);
            let class = class + s.len() - before;
            if let Some(doc) =
                doc_comment_place(s, class).filter(|&i| s.kind(i) == Kind::DocComment)
                && let Some(v) = without_description(&s.at(doc).value)
            {
                s.set_value(doc, v);
                changed = true;
            }
        }
        changed
    }
}

const TAG: &[u8] = b"no-named-arguments";

/// Drops the text after the tag.
fn without_description(doc: &[u8]) -> Option<Vec<u8>> {
    let tag = [b"@", TAG].concat();
    let lines = doc.split_inclusive(|&c| c == b'\n').map(|line| {
        let start = line.windows(tag.len()).position(|part| part == tag);
        match start.filter(|_| line.ends_with(b"\n")) {
            Some(start) => [&line[..start + tag.len()], b"\n"].concat(),
            None => line.to_vec(),
        }
    });
    Some(lines.collect::<Vec<_>>().concat()).filter(|v| v != doc)
}
