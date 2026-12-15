use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes a docblock with no content.
pub struct NoEmptyPhpdoc;

impl Fixer for NoEmptyPhpdoc {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\NoEmptyPhpdocFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/NoEmptyPhpdocFixer.php")
    }

    fn priority(&self) -> i32 {
        3
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if s.kind(i) != Kind::DocComment || !is_empty(&s.at(i).value) {
                i += 1;
                continue;
            }
            s.remove_at(i);
            changed = true;
            // the line break after it goes too
            if i < s.len() && s.kind(i) == Kind::Whitespace && s.at(i).value.starts_with(b"\n") {
                let rest = s.at(i).value[1..].to_vec();
                let on_own_line =
                    i > 0 && s.kind(i - 1) == Kind::Whitespace && s.at(i - 1).has_newline();
                if on_own_line || rest.is_empty() {
                    s.remove_at(i);
                } else {
                    s.set_value(i, rest);
                }
            }
        }
        changed
    }
}

fn is_empty(v: &[u8]) -> bool {
    v.len() >= 5
        && v.starts_with(b"/**")
        && v.ends_with(b"*/")
        && v[3..v.len() - 2]
            .iter()
            .all(|c| matches!(c, b'*' | b' ' | b'\t' | b'\n' | b'\r'))
}
