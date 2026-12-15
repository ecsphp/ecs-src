use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::split_binary_prefix;

/// Quotes the label of a heredoc with nothing to interpolate: "<<<EOT" -> "<<<'EOT'".
pub struct HeredocToNowdoc;

impl Fixer for HeredocToNowdoc {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\StringNotation\HeredocToNowdocFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}StringNotation/HeredocToNowdocFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            // a heredoc with interpolated parts is not a whole literal
            if s.at(i).is_literal()
                && let Some(v) = to_nowdoc(&s.at(i).value)
            {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

fn to_nowdoc(value: &[u8]) -> Option<Vec<u8>> {
    let (prefix, v) = split_binary_prefix(value);
    let rest = v.strip_prefix(b"<<<")?;
    let blanks = rest
        .iter()
        .take_while(|c| matches!(c, b' ' | b'\t'))
        .count();
    let label_len = rest[blanks..]
        .iter()
        .take_while(|&&c| c == b'_' || c.is_ascii_alphanumeric())
        .count();
    // a quoted label has no length here
    if label_len == 0 {
        return None;
    }
    let body = &v[v.iter().position(|&c| c == b'\n')?..];
    if body.iter().any(|c| matches!(c, b'$' | b'\\' | b'{')) {
        return None;
    }
    let (start, after) = v.split_at(3 + blanks);
    let (label, tail) = after.split_at(label_len);
    Some([prefix, start, b"'", label, b"'", tail].concat())
}
