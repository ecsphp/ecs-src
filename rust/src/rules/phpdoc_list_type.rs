use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::char_at;

use super::phpdoc_array_type::edit_types;

/// Writes phpdoc arrays without a key type as lists: "array<int>" -> "list<int>".
pub struct PhpdocListType;

impl Fixer for PhpdocListType {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocListTypeFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocListTypeFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_types(s, to_list)
    }
}

fn to_list(ty: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(ty.len());
    let mut i = 0;
    let mut after_word = false;
    while let Some(c) = char_at(ty, i) {
        let is_array = !after_word
            && ty[i..].len() > 5
            && ty[i..i + 5].eq_ignore_ascii_case(b"array")
            && has_one_argument(&ty[i + 5..]);
        if is_array {
            out.extend_from_slice(b"list");
            i += 5;
            after_word = true;
            continue;
        }
        let len = match c {
            char::REPLACEMENT_CHARACTER => 1,
            c => c.len_utf8(),
        };
        out.extend_from_slice(&ty[i..i + len]);
        after_word = c == '_' || c.is_alphanumeric();
        i += len;
    }
    (out != ty).then_some(out)
}

/// "<type>", where commas only stand in inner generics:
/// /^<(?:[^,<]|<[^>]+>)+(>|\{|\()/
fn has_one_argument(v: &[u8]) -> bool {
    if v[0] != b'<' {
        return false;
    }
    let mut i = 1;
    while let Some(&c) = v.get(i) {
        if c == b',' {
            return false;
        }
        if i > 1 && matches!(c, b'>' | b'{' | b'(') {
            return true;
        }
        if c == b'<' {
            match v[i + 1..].iter().position(|&c| c == b'>') {
                Some(len) if len > 0 => i += len + 1,
                _ => return false,
            }
        }
        i += 1;
    }
    false
}
