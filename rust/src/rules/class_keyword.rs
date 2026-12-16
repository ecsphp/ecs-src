use crate::calls::{ident, punct, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Turns strings with the name of a class in a namespace into "::class".
pub struct ClassKeyword;

impl Fixer for ClassKeyword {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\ClassKeywordFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/ClassKeywordFixer.php")
    }

    fn priority(&self) -> i32 {
        8
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            let t = s.at(i);
            if t.kind != Kind::String || !t.is_literal() || t.is_shell_exec() {
                continue;
            }
            // 'Foo\bar'() calls a function
            let Some(name) =
                class_name(&t.value).filter(|_| !s.is_punct(s.next_meaningful(i), b"("))
            else {
                continue;
            };
            let mut tokens = Vec::new();
            for segment in name.split(|&c| c == b'\\') {
                tokens.extend([punct(b"\\"), ident(segment)]);
            }
            tokens.extend([punct(b"::"), ident(b"class")]);
            let is_word = |j: usize| matches!(s.kind(j), Kind::Ident | Kind::Keyword);
            if i + 1 < s.len() && is_word(i + 1) {
                tokens.push(space());
            }
            if i > 0 && is_word(i - 1) {
                tokens.insert(0, space());
            }
            s.replace_range(i, i, tokens);
            changed = true;
        }
        changed
    }
}

/// The name in a quoted string, without the first "\".
fn class_name(string: &[u8]) -> Option<Vec<u8>> {
    let quote = *string.first().filter(|c| matches!(c, b'\'' | b'"'))?;
    let content = string.get(1..string.len() - 1)?;
    if !string.ends_with(&[quote]) {
        return None;
    }
    let mut name = Vec::new();
    let mut i = 0;
    while i < content.len() {
        if content[i..].starts_with(b"\\\\") {
            i += 1;
        } else if content[i] == b'\\' && quote == b'"' && is_escape(&content[i + 1..]) {
            return None;
        }
        name.push(content[i]);
        i += 1;
    }
    let start = name.iter().take_while(|&&c| c == b'\\').count();
    let name = name.split_off(start);
    let is_word = |c: &u8| *c == b'_' || !c.is_ascii() || c.is_ascii_alphanumeric();
    let is_identifier =
        |v: &[u8]| v.first().is_some_and(|c| !c.is_ascii_digit()) && v.iter().all(is_word);
    (name.contains(&b'\\') && name.split(|&c| c == b'\\').all(is_identifier)).then_some(name)
}

/// What follows a "\" in double quotes makes it another character.
fn is_escape(v: &[u8]) -> bool {
    match v.first() {
        Some(b'n' | b't' | b'r' | b'v' | b'e' | b'f') => true,
        Some(b'x' | b'X') => v.get(1).is_some_and(u8::is_ascii_hexdigit),
        _ => false,
    }
}
