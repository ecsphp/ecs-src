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
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment || !is_empty(&s.at(i).value) {
                continue;
            }
            remove_line_break(s, i);
            s.clear_and_merge_space(i);
            changed = true;
        }
        if changed {
            s.clear_empty_tokens();
        }
        changed
    }
}

/// A docblock on lines of its own takes one line break with it.
fn remove_line_break(s: &mut Stream, i: usize) {
    if i == 0 || i + 1 >= s.len() || s.kind(i - 1) != Kind::Whitespace {
        return;
    }
    let is_after_tag = s.space_after_tag(i - 1).is_empty();
    let before = if is_after_tag {
        s.at(i - 1).value.as_slice()
    } else {
        s.space_after_tag(i - 1)
    };
    let after = s.at(i + 1).value.as_slice();
    let line_break = match after {
        [b'\r', b'\n', ..] => 2,
        [b'\r' | b'\n', ..] => 1,
        _ => 0,
    };
    if !before.contains(&b'\n') || s.kind(i + 1) != Kind::Whitespace || line_break == 0 {
        return;
    }
    let rest = after[line_break..].to_vec();
    if !is_after_tag {
        let v = &s.at(i - 1).value;
        let len = v
            .iter()
            .rposition(|c| !matches!(c, b' ' | b'\t'))
            .map_or(0, |p| p + 1);
        let kept = v[..len].to_vec();
        s.set_value(i - 1, kept);
    }
    s.set_value(i + 1, rest);
}

fn is_empty(v: &[u8]) -> bool {
    v.len() >= 5
        && v.starts_with(b"/**")
        && v.ends_with(b"*/")
        && v[3..v.len() - 2]
            .iter()
            .all(|c| matches!(c, b'*' | b' ' | b'\t' | b'\n' | b'\r'))
}
