use crate::calls::{arguments, ident, punct};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::{fix_test_bodies, targets};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Replaces setExpectedException() with a call per expectation.
#[derive(Clone, Copy)]
pub struct PhpUnitExpectation {
    /// The method for a pattern, None when PHPUnit has none yet.
    pub pattern_method: Option<&'static [u8]>,
}

const MATCHES: &[u8] = b"expectExceptionMessageMatches";

impl Default for PhpUnitExpectation {
    fn default() -> Self {
        Self {
            pattern_method: Some(MATCHES),
        }
    }
}

impl Fixer for PhpUnitExpectation {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitExpectationFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitExpectationFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let pattern_method = if targets(options, 8, 4) {
            Some(MATCHES)
        } else {
            targets(options, 5, 6).then_some(&b"expectExceptionMessageRegExp"[..])
        };
        Some(Box::new(Self { pattern_method }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_test_bodies(s, |s, open, close| {
            let mut changed = false;
            for this in (open..close).rev() {
                changed |= split_call(s, this, self.pattern_method).is_some();
            }
            changed
        })
    }
}

/// Rewrites "$this->setExpectedException(...)" at this.
fn split_call(s: &mut Stream, this: usize, pattern_method: Option<&'static [u8]>) -> Option<()> {
    let operator = s.next_meaningful(this).filter(|&n| {
        s.at(this).is(Kind::Variable, b"$this") && s.is_any_punct(Some(n), &[b"->", b"?->"])
    })?;
    let name = s.next_meaningful(operator)?;
    let (first, message): (&[u8], &[u8]) = match s.at(name).value.as_slice() {
        b"setExpectedException" => (b"expectException", b"expectExceptionMessage"),
        b"setExpectedExceptionRegExp" => (b"expectException", pattern_method?),
        b"expectExceptionMessageRegExp" if pattern_method == Some(MATCHES) => (MATCHES, b""),
        _ => return None,
    };
    let open = s
        .next_meaningful(name)
        .filter(|&open| s.is_punct(Some(open), b"("))?;
    let close = s.match_forward(open)?;
    let arguments = arguments(s, open, close);
    let is_statement = s.is_any_punct(s.prev_meaningful(this), &[b";", b"{", b"}"])
        && s.is_punct(s.next_meaningful(close), b";");
    let is_split = arguments.len() > 1;
    if is_split && (message.is_empty() || !is_statement || !are_plain(s, &arguments))
        || arguments.len() > 3
    {
        return None;
    }

    if let Some(comma) = s
        .prev_meaningful(close)
        .filter(|&comma| s.is_punct(Some(comma), b","))
    {
        if s.kind(comma + 1) == Kind::Whitespace {
            s.clear(comma + 1);
        }
        s.clear(comma);
    }
    let line = [&b"\n"[..], s.detect_indent(this).as_slice()].concat();
    let mut is_multiline = false;
    let methods = [message, b"expectExceptionCode"];
    for (&(start, _), method) in arguments.iter().skip(1).zip(methods).rev() {
        let comma = s.prev_meaningful(start)?;
        if method == message && is_last_null(s, comma) {
            let null = s.next_meaningful(comma)?;
            if s.kind(comma + 1) == Kind::Whitespace {
                s.clear_and_merge_space(comma + 1);
            }
            s.clear_and_merge_space(comma);
            s.clear_and_merge_space(null);
            continue;
        }
        let has_space = s.kind(start) == Kind::Whitespace;
        is_multiline |= has_space && s.at(start).has_newline();
        let space = |v: &[u8]| Token::new(Kind::Whitespace, v);
        let mut call = vec![
            space(&line),
            Token::new(Kind::Variable, b"$this"),
            punct(b"->"),
            ident(method),
            punct(b"("),
        ];
        let mut end = vec![punct(b")"), punct(b";")];
        if is_multiline {
            call.push(space(&[&line, s.indent().as_bytes()].concat()));
            end.insert(0, space(&line));
        }
        if has_space {
            s.replace_range(start, start, call);
        } else {
            s.insert_slice_at(start, call);
        }
        s.replace_range(comma, comma, end);
    }
    s.set_value(name, first);
    Some(())
}

/// No argument is named or spread.
fn are_plain(s: &Stream, arguments: &[(usize, usize)]) -> bool {
    arguments.iter().all(|&(start, _)| {
        let first = s.next_meaningful(start - 1);
        let colon = first.and_then(|first| s.next_meaningful(first));
        !s.is_punct(first, b"...") && !colon.is_some_and(|i| s.is_named_argument_colon(i))
    })
}

/// Only "null" follows the comma in the call.
fn is_last_null(s: &Stream, comma: usize) -> bool {
    s.next_meaningful(comma).is_some_and(|null| {
        s.kind(null) == Kind::Ident
            && s.at(null).value.eq_ignore_ascii_case(b"null")
            && s.is_punct(s.next_meaningful(null), b")")
    })
}
