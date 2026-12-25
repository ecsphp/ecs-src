use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Replaces the short open tag "<?" with "<?php"; "<?=" is left alone.
/// A "<?" is inline HTML until then, as PHP runs with short_open_tag off.
pub struct FullOpeningTag;

impl Fixer for FullOpeningTag {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpTag\FullOpeningTagFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpTag/FullOpeningTagFixer.php")
    }

    fn priority(&self) -> i32 {
        98
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind == Kind::OpenTag
                && t.value != b"<?php"
                && t.value.eq_ignore_ascii_case(b"<?php")
            {
                s.set_value(i, b"<?php");
                changed = true;
            }
        }
        // each new tag turns the inline HTML after it into code, where a "<?"
        // of a string or a comment stays
        while let Some(at) = short_tag(s) {
            let mut src = s.render();
            src.splice(at..at + 2, *b"<?php");
            s.reload(&src);
            changed = true;
        }
        changed
    }
}

/// The offset in the source of the first "<?" of inline HTML that whitespace
/// or the end of the file follows.
fn short_tag(s: &Stream) -> Option<usize> {
    let mut offset = 0;
    for (i, t) in s.tokens().iter().enumerate() {
        if t.kind == Kind::InlineHtml {
            let v = &t.value;
            for at in (0..v.len().saturating_sub(1)).filter(|&at| v[at..].starts_with(b"<?")) {
                match v.get(at + 2) {
                    Some(c) if c.is_ascii_whitespace() || *c == 0x0b => return Some(offset + at),
                    None if i + 1 == s.len() => return Some(offset + at),
                    _ => {}
                }
            }
        }
        offset += t.value.len();
    }
    None
}
