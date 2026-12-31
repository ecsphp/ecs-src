use crate::doc_lines::{annotations, split_lines, tag_name};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::lexer::lex;
use crate::phpunit::{fix_test_bodies, targets};
use crate::sniff_options::flag;
use crate::stream::Stream;
use crate::tagged_comments::find;
use crate::text::is_space;
use crate::token::{Kind, Token};

/// Replaces "@expectedException" with a call of setExpectedException().
#[derive(Clone, Copy)]
pub struct PhpUnitNoExpectationAnnotation {
    /// "Foo::class" instead of "'Foo'".
    pub use_class_const: bool,
    /// setExpectedExceptionRegExp() exists.
    pub has_pattern: bool,
}

impl Default for PhpUnitNoExpectationAnnotation {
    fn default() -> Self {
        Self {
            use_class_const: true,
            has_pattern: true,
        }
    }
}

impl Fixer for PhpUnitNoExpectationAnnotation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitNoExpectationAnnotationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitNoExpectationAnnotationFixer.php")
    }

    fn priority(&self) -> i32 {
        10
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            use_class_const: flag(options, "use_class_const", true),
            has_pattern: targets(options, 4, 3),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_test_bodies(s, |s, open, close| {
            let mut changed = false;
            for i in (open..close).rev() {
                changed |=
                    s.is_keyword(Some(i), b"function") && expect_in_body(s, i, *self).is_some();
            }
            changed
        })
    }
}

fn expect_in_body(
    s: &mut Stream,
    function: usize,
    options: PhpUnitNoExpectationAnnotation,
) -> Option<()> {
    let name = s.next_meaningful(function)?;
    let brace = s
        .next_punct(function, &[b";", b"{"])
        .filter(|&brace| s.kind(name) == Kind::Ident && s.is_punct(Some(brace), b"{"))?;
    let doc = doc_comment(s, function)?;
    let mut lines = split_lines(&s.at(doc).value);
    let mut expected = Expected::default();
    for annotation in annotations(&lines) {
        let annotated = &mut lines[annotation.start..=annotation.end];
        let tag = tag_name(annotated);
        let field = match tag.as_slice() {
            b"expectedException" => &mut expected.class,
            b"expectedExceptionCode" => &mut expected.code,
            b"expectedExceptionMessage" => &mut expected.message,
            b"expectedExceptionMessageRegExp" => &mut expected.pattern,
            _ => continue,
        };
        *field = Some(content(&annotated.concat(), &tag));
        annotated.fill(Vec::new());
    }
    let call = expected.call(options)?;
    let mut text = lines.concat();
    if text.is_empty() {
        text = b"/** */".to_vec();
    }
    // a tag on the first or last line takes the ends of the comment with it
    if !text.starts_with(b"/**") || !text.ends_with(b"*/") {
        return None;
    }
    let line = [
        &b"\n"[..],
        s.detect_indent(doc).as_slice(),
        s.indent().as_bytes(),
    ]
    .concat();
    let mut tokens = vec![Token::new(Kind::Whitespace, line)];
    // without "<?php" and the space after it
    tokens.extend(
        lex(&[&b"<?php "[..], call.as_slice()].concat())
            .into_iter()
            .skip(2),
    );
    if s.kind(brace + 1) == Kind::Whitespace {
        let space = [&b"\n"[..], s.at(brace + 1).value.as_slice()].concat();
        s.set_value(brace + 1, space);
    }
    s.insert_slice_at(brace + 1, tokens);
    s.set_value(doc, text);
    Some(())
}

/// The doc comment right before the method and its modifiers.
fn doc_comment(s: &Stream, function: usize) -> Option<usize> {
    let modifiers: &[&[u8]] = &[b"public", b"protected", b"private", b"final", b"abstract"];
    let mut i = s.prev_non_whitespace(function)?;
    while s.kind(i) == Kind::Comment || s.is_any_keyword(Some(i), modifiers) {
        i = s.prev_non_whitespace(i)?;
    }
    (s.kind(i) == Kind::DocComment).then_some(i)
}

/// What follows the tag, with its lines joined by spaces.
fn content(annotation: &[u8], tag: &[u8]) -> Vec<u8> {
    let is_space = |c: u8| is_space(c) || c == 0x0b;
    let skip_space = |v: &[u8]| v.iter().take_while(|&&c| is_space(c)).count();
    let tag = [b"@", tag].concat();
    let Some(at) = find(annotation, 0, &tag) else {
        return Vec::new();
    };
    let v = &annotation[at + tag.len()..];
    let v = &v[skip_space(v)..];
    let v = match v.strip_suffix(b"*/") {
        Some(v) => &v[..v.iter().rposition(|&c| c != b'*').map_or(0, |p| p + 1)],
        None => v,
    };
    let mut out: Vec<u8> = Vec::new();
    for line in v.split(|c| matches!(c, b'\n' | b'\r')) {
        if out.is_empty() {
            out.extend_from_slice(line);
            continue;
        }
        let text = &line[skip_space(line)..];
        let text = text.strip_prefix(b"*").unwrap_or(text);
        out.truncate(out.trim_ascii_end().len());
        out.push(b' ');
        out.extend_from_slice(&text[skip_space(text)..]);
    }
    out.truncate(out.trim_ascii_end().len());
    out
}

#[derive(Default)]
struct Expected {
    class: Option<Vec<u8>>,
    code: Option<Vec<u8>>,
    message: Option<Vec<u8>>,
    pattern: Option<Vec<u8>>,
}

impl Expected {
    /// None when a value is not valid in code, or there is no class.
    fn call(&self, options: PhpUnitNoExpectationAnnotation) -> Option<Vec<u8>> {
        let class = self.class.as_ref()?;
        let slashes = class.iter().take_while(|&&c| c == b'\\').count();
        let class = class[slashes..].trim_ascii_end();
        if !is_class_name(class) {
            return None;
        }
        let (method, text): (&[u8], _) = match (&self.message, &self.pattern) {
            (Some(_), Some(_)) => return None,
            (None, Some(_)) if !options.has_pattern => return None,
            (None, Some(pattern)) => (b"setExpectedExceptionRegExp", Some(pattern)),
            (message, None) => (b"setExpectedException", message.as_ref()),
        };
        let class = if options.use_class_const {
            [b"\\", class, b"::class"].concat()
        } else {
            [b"'", class, b"'"].concat()
        };
        let mut call = [&b"$this->"[..], method, b"(", &class].concat();
        match text {
            Some(text) => {
                call.extend_from_slice(b", '");
                for &c in text {
                    if matches!(c, b'\\' | b'\'') {
                        call.push(b'\\');
                    }
                    call.push(c);
                }
                call.push(b'\'');
            }
            None if self.code.is_some() => call.extend_from_slice(b", null"),
            None => {}
        }
        if let Some(code) = &self.code {
            if !is_code(code) {
                return None;
            }
            call.extend([&b", "[..], code.as_slice()].concat());
        }
        call.extend_from_slice(b");");
        Some(call)
    }
}

fn is_name(v: &[u8]) -> bool {
    !v.is_empty()
        && !v[0].is_ascii_digit()
        && v.iter()
            .all(|&c| c == b'_' || c >= 0x80 || c.is_ascii_alphanumeric())
}

fn is_class_name(v: &[u8]) -> bool {
    v.split(|&c| c == b'\\').all(is_name)
}

/// A number or a constant.
fn is_code(v: &[u8]) -> bool {
    let digits = v.strip_prefix(b"-").unwrap_or(v);
    if !digits.is_empty() && digits.iter().all(u8::is_ascii_digit) {
        return true;
    }
    let name = v.strip_prefix(b"\\").unwrap_or(v);
    match name.windows(2).position(|part| part == b"::") {
        Some(at) => is_class_name(&name[..at]) && is_name(&name[at + 2..]),
        None => is_class_name(name),
    }
}
