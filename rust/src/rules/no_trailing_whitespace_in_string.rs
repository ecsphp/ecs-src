use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::{char_at, is_hspace, is_vspace, skip_chars};
use crate::token::Kind;

/// Removes spaces and tabs at the end of lines in strings and inline HTML.
pub struct NoTrailingWhitespaceInString;

impl Fixer for NoTrailingWhitespaceInString {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\StringNotation\NoTrailingWhitespaceInStringFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}StringNotation/NoTrailingWhitespaceInStringFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let last = s.len().saturating_sub(1);
        for i in 0..s.len() {
            if !matches!(s.kind(i), Kind::String | Kind::InlineHtml) {
                continue;
            }
            let ends_file = i == last && s.kind(i) == Kind::InlineHtml;
            let v = trim_lines(&s.at(i).value, ends_file);
            if v != s.at(i).value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

fn trim_lines(v: &[u8], ends_file: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        let end = skip_chars(v, i, is_hspace);
        let is_trailing = match char_at(v, end) {
            Some(c) => is_vspace(c),
            None => ends_file,
        };
        if !is_trailing {
            out.extend_from_slice(&v[i..end]);
        }
        let Some(c) = char_at(v, end) else {
            break;
        };
        // a byte that is not UTF-8 counts as a character of its own
        let len = if v[end..].starts_with(c.encode_utf8(&mut [0; 4]).as_bytes()) {
            c.len_utf8()
        } else {
            1
        };
        out.extend_from_slice(&v[end..end + len]);
        i = end + len;
    }
    out
}
