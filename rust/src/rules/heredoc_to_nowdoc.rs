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
    let (opening, body) = rest[blanks..].split_at(rest[blanks..].iter().position(|&c| c == b'\n')?);
    let line_end = opening.strip_suffix(b"\r").unwrap_or(opening);
    let label = line_end
        .strip_prefix(b"\"")
        .and_then(|label| label.strip_suffix(b"\""))
        .unwrap_or(line_end);
    let is_label = |&c: &u8| c == b'_' || c >= 0x80 || c.is_ascii_alphanumeric();
    if label.is_empty() || !label.iter().all(is_label) {
        return None;
    }
    Some(
        [
            prefix,
            &v[..3 + blanks],
            b"'",
            label,
            b"'",
            &opening[line_end.len()..],
            &unescape(body)?,
        ]
        .concat(),
    )
}

/// The text without the escapes of "\\" and "$", None with any other escape or
/// a variable.
fn unescape(body: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(body.len());
    let mut i = 0;
    while i < body.len() {
        let next = body.get(i + 1);
        match body[i] {
            b'\\' => {
                out.push(*next.filter(|c| matches!(c, b'\\' | b'$'))?);
                i += 1;
            }
            b'$' if next.is_some_and(|&c| {
                c == b'_' || c == b'{' || c >= 0x80 || c.is_ascii_alphabetic()
            }) =>
            {
                return None;
            }
            b'{' if next == Some(&b'$') => return None,
            c => out.push(c),
        }
        i += 1;
    }
    Some(out)
}
