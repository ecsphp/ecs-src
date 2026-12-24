use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Part, Token, split_binary_prefix};

/// Replaces invisible characters, in strings with their escape sequence.
#[derive(Clone, Copy)]
pub struct NonPrintableCharacter {
    pub use_escape_sequences_in_strings: bool,
}

impl Default for NonPrintableCharacter {
    fn default() -> Self {
        NonPrintableCharacter {
            use_escape_sequences_in_strings: true,
        }
    }
}

impl Fixer for NonPrintableCharacter {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Basic\NonPrintableCharacterFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Basic/NonPrintableCharacterFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        let escapes = options.get("use_escape_sequences_in_strings");
        if let Some(v) = escapes.and_then(Value::as_bool) {
            f.use_escape_sequences_in_strings = v;
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.has_non_ascii()
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if !is_found(&t.value) {
                continue;
            }
            let fixed = match t.kind {
                Kind::Comment | Kind::DocComment => {
                    let v = replace(&t.value, false);
                    let end = v.windows(2).position(|part| part == b"*/");
                    let is_closed_early = v.starts_with(b"/*") && end != Some(v.len() - 2);
                    (!is_closed_early).then_some(v)
                }
                Kind::InlineHtml => Some(replace(&t.value, false)),
                Kind::Variable => Some(replace(&t.value, false)).filter(|v| !v.contains(&b' ')),
                Kind::String if self.use_escape_sequences_in_strings => fix_string(t),
                Kind::String => Some(replace_in_string(t)),
                _ => None,
            };
            if let Some(fixed) = fixed.filter(|fixed| *fixed != t.value) {
                s.set_value(i, fixed);
                changed = true;
            }
        }
        changed
    }
}

/// The characters, what they look like and their escape sequence.
const CHARACTERS: &[(&str, &[u8], &[u8])] = &[
    ("\u{200b}", b"", b"\\u{200b}"),
    ("\u{2007}", b" ", b"\\u{2007}"),
    ("\u{202f}", b" ", b"\\u{202f}"),
    ("\u{2060}", b"", b"\\u{2060}"),
    ("\u{a0}", b" ", b"\\u{a0}"),
];

fn is_found(v: &[u8]) -> bool {
    // all of them start with one of these bytes
    v.iter()
        .enumerate()
        .filter(|&(_, c)| matches!(c, 0xc2 | 0xe2))
        .any(|(i, _)| character_at(&v[i..]).is_some())
}

fn character_at(v: &[u8]) -> Option<&'static (&'static str, &'static [u8], &'static [u8])> {
    CHARACTERS
        .iter()
        .find(|(c, ..)| v.starts_with(c.as_bytes()))
}

fn replace(v: &[u8], with_escapes: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        if let Some((c, plain, escape)) = character_at(&v[i..]) {
            out.extend_from_slice(if with_escapes { escape } else { plain });
            i += c.len();
        } else {
            out.push(v[i]);
            i += 1;
        }
    }
    out
}

/// The string without the characters; the opening line of a heredoc stays.
fn replace_in_string(t: &Token) -> Vec<u8> {
    let v = &t.value;
    let (prefix, rest) = split_binary_prefix(v);
    if !t.opens_string() || !rest.starts_with(b"<<<") {
        return replace(v, false);
    }
    let start = prefix.len()
        + rest
            .iter()
            .position(|c| matches!(c, b'\r' | b'\n'))
            .unwrap_or(0);
    [&v[..start], &replace(&v[start..], false)].concat()
}

fn fix_string(t: &Token) -> Option<Vec<u8>> {
    let (prefix, v) = split_binary_prefix(&t.value);
    if !t.opens_string() {
        return Some(replace(v, true));
    }
    if v.starts_with(b"'") {
        // only double quotes know escape sequences
        let body = v.strip_prefix(b"'")?.strip_suffix(b"'")?;
        let body = escape_for_double_quotes(body, true);
        return Some([prefix, b"\"", &replace(&body, true), b"\""].concat());
    }
    if !v.starts_with(b"<<<") {
        return Some([prefix, &replace(v, true)].concat());
    }
    let is_break = |c: &u8| matches!(c, b'\r' | b'\n');
    let (start, body) = v.split_at(v.iter().position(is_break)?);
    let is_nowdoc = start.contains(&b'\'');
    let start: Vec<u8> = start.iter().copied().filter(|&c| c != b'\'').collect();
    let body = if is_nowdoc && t.part == Part::Whole {
        escape_for_double_quotes(body, false)
    } else {
        body.to_vec()
    };
    Some([prefix, &start, &replace(&body, true)].concat())
}

/// The same text where "$" and backslashes have a meaning.
fn escape_for_double_quotes(v: &[u8], is_quoted: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        match (v[i], v.get(i + 1)) {
            (b'\\', Some(b'\'')) if is_quoted => {
                out.push(b'\'');
                i += 1;
            }
            (b'\\', next) => {
                out.extend_from_slice(b"\\\\");
                i += usize::from(next == Some(&b'\\') && is_quoted);
            }
            (b'$', _) => out.extend_from_slice(b"\\$"),
            (b'"', _) if is_quoted => out.extend_from_slice(b"\\\""),
            (c, _) => out.push(c),
        }
        i += 1;
    }
    out
}
