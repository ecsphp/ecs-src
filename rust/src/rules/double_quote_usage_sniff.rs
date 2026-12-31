use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Part, split_binary_prefix};

/// Turns a double-quoted string that needs no double quotes into a
/// single-quoted one: "\"x\$" -> '"x$'.
pub struct DoubleQuoteUsageSniff;

impl Fixer for DoubleQuoteUsageSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Strings\DoubleQuoteUsageSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Strings/DoubleQuoteUsageSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut open_strings = 0;
        for i in 0..s.len() {
            let t = s.at(i);
            open_strings += usize::from(t.part == Part::Head);
            open_strings -= usize::from(t.part == Part::Tail).min(open_strings);
            if open_strings > 0 || !t.is_literal() {
                continue;
            }
            let (prefix, quoted) = split_binary_prefix(&t.value);
            let Some(text) = quoted
                .strip_prefix(b"\"")
                .and_then(|v| v.strip_suffix(b"\""))
            else {
                continue;
            };
            // PHP_CodeSniffer takes "b" for a cast, but not "B"
            if prefix == b"B" || needs_double_quotes(text) || has_dynamic_name(text) {
                continue;
            }
            let mut value = [prefix, b"'"].concat();
            let mut rest = text;
            while let Some((&c, tail)) = rest.split_first() {
                if c != b'\\' || !matches!(tail.first(), Some(b'"' | b'$')) {
                    value.push(c);
                }
                rest = tail;
            }
            value.push(b'\'');
            s.set_value(i, value);
            changed = true;
        }
        changed
    }
}

/// text holds a "'" or something that looks like an escape sequence.
fn needs_double_quotes(text: &[u8]) -> bool {
    let escape = |pair: &[u8]| pair[0] == b'\\' && b"01234567nrftvxbeu".contains(&pair[1]);
    text.contains(&b'\'') || text.windows(2).any(escape) || has_upper_hex_escape(text)
}

/// text holds a "${name}".
fn has_dynamic_name(text: &[u8]) -> bool {
    let mut rest = text;
    while let [c, tail @ ..] = rest {
        if *c == b'$' && tail.first() == Some(&b'{') {
            return true;
        }
        rest = tail.get(usize::from(*c == b'\\')..).unwrap_or_default();
    }
    false
}

/// PHP reads "\X41" like "\x41", which PHP_CodeSniffer misses.
fn has_upper_hex_escape(text: &[u8]) -> bool {
    let mut i = 0;
    while i + 2 < text.len() {
        if text[i] == b'\\' {
            if text[i + 1] == b'X' && text[i + 2].is_ascii_hexdigit() {
                return true;
            }
            i += 1;
        }
        i += 1;
    }
    false
}
