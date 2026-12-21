use crate::calls::scopes;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::imports::Imports;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Turns "Foo::class" into a string with the full name of the class.
pub struct ClassKeywordRemove;

impl Fixer for ClassKeywordRemove {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\ClassKeywordRemoveFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/ClassKeywordRemoveFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"class")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        s.clear_empty_tokens();
        let names: Vec<(usize, usize)> = (0..s.len())
            .filter(|&i| s.at(i).value.eq_ignore_ascii_case(b"class"))
            .filter_map(|i| Some((name_start(s, i)?, i)))
            .collect();
        if names.is_empty() {
            return false;
        }
        let imports = Imports::find(s).parse(s);
        let scopes = scopes(s);
        let mut strings = Vec::new();
        for &(start, class) in &names {
            let scope = scopes.iter().find(|x| (x.start..=x.end).contains(&start));
            let is_visible = |i: usize| scope.is_none_or(|x| (x.start..=x.end).contains(&i));
            let namespace = scope.map_or(Vec::new(), |scope| namespace_name(s, scope.start));
            let name = s.tokens()[start..class - 1].iter();
            let name: Vec<u8> = name
                .filter(|t| !t.is_trivia() && !t.is(Kind::Punct, b"::"))
                .flat_map(|t| t.value.iter().copied())
                .collect();
            let first_len = name.iter().position(|&c| c == b'\\').unwrap_or(name.len());
            let (first, rest) = name.split_at(first_len);
            let import = imports
                .iter()
                .filter(|import| is_visible(import.start))
                .filter_map(|import| import.class())
                .find(|(_, short)| short.eq_ignore_ascii_case(first));
            let full = match import {
                _ if first.is_empty() => rest[1..].to_vec(),
                _ if first.eq_ignore_ascii_case(b"namespace") => [&namespace, rest].concat(),
                Some((full, _)) => [full, rest].concat(),
                None if namespace.is_empty() => name,
                None => [&namespace, &b"\\"[..], &name].concat(),
            };
            let full = full.strip_prefix(b"\\").unwrap_or(&full);
            strings.push([b"'", full, b"'"].concat());
        }
        for (&(start, class), string) in names.iter().zip(strings).rev() {
            for i in start..=class {
                let t = s.at(i);
                if !t.is_comment() && !(t.kind == Kind::Whitespace && t.has_newline()) {
                    s.clear(i);
                }
            }
            s.insert_at(start, Token::new(Kind::String, string));
        }
        s.clear_empty_tokens();
        true
    }
}

/// The start of the class name before the "class" at i.
fn name_start(s: &Stream, i: usize) -> Option<usize> {
    let colons = s
        .prev_meaningful(i)
        .filter(|&p| s.is_punct(Some(p), b"::"))?;
    let is_word = |j: usize| matches!(s.kind(j), Kind::Ident | Kind::Keyword);
    let last = s.prev_meaningful(colons).filter(|&j| is_word(j))?;
    let is_call = s.is_punct(s.next_meaningful(i), b"(");
    let is_relative = [&b"self"[..], b"parent", b"static"]
        .iter()
        .any(|word| s.at(last).value.eq_ignore_ascii_case(word));
    // "$a->b::class" and "A::B::class" are of an object
    if is_call || is_relative || s.is_member_name(last) {
        return None;
    }
    let mut start = last;
    while let Some(slash) = s
        .prev_meaningful(start)
        .filter(|&p| s.is_punct(Some(p), b"\\"))
    {
        start = slash;
        let Some(segment) = s.prev_meaningful(slash).filter(|&j| {
            s.kind(j) == Kind::Ident
                || s.is_keyword(Some(j), b"namespace")
                || (s.kind(j) == Kind::Keyword && s.is_punct(s.prev_meaningful(j), b"\\"))
        }) else {
            break;
        };
        start = segment;
    }
    let is_name = start != last || s.kind(last) == Kind::Ident;
    is_name.then_some(start)
}

/// The name in the declaration at i, empty without one.
pub(super) fn namespace_name(s: &Stream, i: usize) -> Vec<u8> {
    if !s.is_keyword(Some(i), b"namespace") {
        return Vec::new();
    }
    s.tokens()[i + 1..]
        .iter()
        .filter(|t| !t.is_trivia())
        .take_while(|t| !t.is(Kind::Punct, b";") && !t.is(Kind::Punct, b"{"))
        .flat_map(|t| t.value.iter().copied())
        .collect()
}
