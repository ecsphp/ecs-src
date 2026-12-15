use crate::docblock::Docblock;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Aligns a docblock to the code it documents.
pub struct PhpdocIndent;

impl Fixer for PhpdocIndent {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocIndentFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocIndentFixer.php")
    }

    fn priority(&self) -> i32 {
        20
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 1..s.len() {
            let on_own_line =
                s.kind(i - 1) == Kind::Whitespace && s.at(i - 1).value.contains(&b'\n');
            if s.kind(i) != Kind::DocComment || !on_own_line {
                continue;
            }
            let Some(next) = s.next_meaningful(i).filter(|&n| s.at(n).value != b"}") else {
                continue;
            };
            let Some(mut doc) = Docblock::parse(&s.at(i).value).filter(|doc| !doc.is_single_line())
            else {
                continue;
            };
            let indent = if s.kind(next - 1) == Kind::Whitespace {
                split_indent(&s.at(next - 1).value).1.to_vec()
            } else {
                Vec::new()
            };
            if doc.reindent(&indent) {
                s.set_value(i, doc.render());
                changed = true;
            }
            let (breaks, old) = split_indent(&s.at(i - 1).value);
            if old != indent {
                let v = [breaks, &indent].concat();
                s.set_value(i - 1, v);
                changed = true;
            }
        }
        changed
    }
}

/// Splits whitespace after its last line break.
fn split_indent(v: &[u8]) -> (&[u8], &[u8]) {
    v.split_at(v.iter().rposition(|&c| c == b'\n').map_or(0, |p| p + 1))
}
