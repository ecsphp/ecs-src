use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Trims spaces just inside an attribute: "#[ Foo ]" -> "#[Foo]".
pub struct AttributeBlockNoSpaces;

impl Fixer for AttributeBlockNoSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\AttributeNotation\AttributeBlockNoSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}AttributeNotation/AttributeBlockNoSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if let Some(end) = s.attribute_end(i) {
                if end - 1 > i && s.kind(end - 1) == Kind::Whitespace {
                    let v = &s.at(end - 1).value;
                    let keep = v.iter().rposition(|c| !is_blank(c)).map_or(0, |p| p + 1);
                    changed |= keep_part(s, end - 1, 0, keep);
                }
                if s.kind(i + 1) == Kind::Whitespace {
                    let v = &s.at(i + 1).value;
                    let (from, to) = (
                        v.iter().position(|c| !is_blank(c)).unwrap_or(v.len()),
                        v.len(),
                    );
                    changed |= keep_part(s, i + 1, from, to);
                }
            }
            i += 1;
        }
        changed
    }
}

fn is_blank(c: &u8) -> bool {
    matches!(c, b' ' | b'\t')
}

/// Cuts the token at i down to value[from..to], or removes it when that is empty.
fn keep_part(s: &mut Stream, i: usize, from: usize, to: usize) -> bool {
    let v = &s.at(i).value;
    if to - from == v.len() {
        return false;
    }
    let part = v[from..to].to_vec();
    if part.is_empty() {
        s.remove_at(i);
    } else {
        s.set_value(i, part);
    }
    true
}
