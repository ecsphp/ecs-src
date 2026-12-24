use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Part, Token, split_binary_prefix};

/// Escapes backslashes that start no escape sequence in double-quoted strings
/// and heredocs, and unescapes them in single-quoted strings.
#[derive(Clone, Copy)]
pub struct StringImplicitBackslashes {
    pub single_quoted: Mode,
    pub double_quoted: Mode,
    pub heredoc: Mode,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Escape,
    Unescape,
    Ignore,
}

impl Default for StringImplicitBackslashes {
    fn default() -> Self {
        StringImplicitBackslashes {
            single_quoted: Mode::Unescape,
            double_quoted: Mode::Escape,
            heredoc: Mode::Escape,
        }
    }
}

impl Fixer for StringImplicitBackslashes {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}StringNotation/StringImplicitBackslashesFixer.php")
    }

    fn priority(&self) -> i32 {
        15
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_kind(Kind::String)
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        // blink unescapes on any other word
        let mode = |key: &str, default: Mode| match options.get(key).and_then(Value::as_str) {
            None | Some("") => default,
            Some("escape") => Mode::Escape,
            Some("ignore") => Mode::Ignore,
            Some(_) => Mode::Unescape,
        };
        f.single_quoted = mode("single_quoted", f.single_quoted);
        f.double_quoted = mode("double_quoted", f.double_quoted);
        f.heredoc = mode("heredoc", f.heredoc);
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_strings(s, self)
    }
}

/// StringImplicitBackslashes that leaves single-quoted strings alone, as the
/// deprecated EscapeImplicitBackslashesFixer configures it.
pub struct StringImplicitBackslashesNotSingleQuoted;

impl Fixer for StringImplicitBackslashesNotSingleQuoted {
    fn name(&self) -> &'static str {
        StringImplicitBackslashes::default().name()
    }

    fn source_url(&self) -> String {
        StringImplicitBackslashes::default().source_url()
    }

    fn priority(&self) -> i32 {
        StringImplicitBackslashes::default().priority()
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let modes = StringImplicitBackslashes {
            single_quoted: Mode::Ignore,
            ..Default::default()
        };
        fix_strings(s, &modes)
    }
}

fn fix_strings(s: &mut Stream, modes: &StringImplicitBackslashes) -> bool {
    let mut changed = false;
    // the literals that are open: interpolated code can hold strings
    let mut open = Vec::new();
    for i in 0..s.len() {
        let t = s.at(i);
        if t.kind != Kind::String {
            continue;
        }
        if t.opens_string() {
            open.push(syntax(t));
        }
        let syntax = open.last().copied().unwrap_or(Syntax::Other);
        if t.closes_string() {
            open.pop();
        }
        let mode = match syntax {
            Syntax::SingleQuoted => modes.single_quoted,
            Syntax::DoubleQuoted => modes.double_quoted,
            Syntax::Heredoc | Syntax::Shell => modes.heredoc,
            Syntax::Other => Mode::Ignore,
        };
        if !t.value.contains(&b'\\') || mode == Mode::Ignore {
            continue;
        }
        let v = fix_backslashes(t, syntax, mode == Mode::Escape);
        if v != t.value {
            s.set_value(i, v);
            changed = true;
        }
    }
    changed
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Syntax {
    SingleQuoted,
    DoubleQuoted,
    Heredoc,
    Shell,
    /// A nowdoc
    Other,
}

fn syntax(t: &Token) -> Syntax {
    let (_, v) = split_binary_prefix(&t.value);
    if let Some(marker) = v.strip_prefix(b"<<<") {
        let is_nowdoc = marker.trim_ascii_start().starts_with(b"'");
        return if is_nowdoc {
            Syntax::Other
        } else {
            Syntax::Heredoc
        };
    }
    match v.first() {
        Some(b'\'') => Syntax::SingleQuoted,
        Some(b'"') => Syntax::DoubleQuoted,
        Some(b'`') => Syntax::Shell,
        _ => Syntax::Other,
    }
}

fn fix_backslashes(t: &Token, syntax: Syntax, escape: bool) -> Vec<u8> {
    let v = &t.value;
    // the closing marker of a heredoc is no text
    let is_break = |c: &u8| matches!(c, b'\r' | b'\n');
    let end = if syntax == Syntax::Heredoc && t.closes_string() {
        v.iter().rposition(is_break).map_or(0, |br| br + 1)
    } else {
        v.len()
    };
    let mut out = Vec::with_capacity(v.len() + 2);
    let mut i = 0;
    while i < v.len() {
        if v[i] != b'\\' || i >= end {
            out.push(v[i]);
            i += 1;
            continue;
        }
        let count = v[i..end].iter().take_while(|&&c| c == b'\\').count();
        i += count;
        out.resize(out.len() + count, b'\\');
        let is_escaped = count % 2 == 0;
        // "\{$a}" is a backslash, a "{" and a variable, but "\\{$a}" is not
        let opens_code = t.part != Part::Whole && &v[i..end] == b"{" && !t.closes_string();
        if starts_sequence(&v[i..end], syntax) || opens_code {
            continue;
        }
        if !escape && is_escaped {
            out.pop();
        } else if escape && !is_escaped {
            out.push(b'\\');
        }
    }
    out
}

/// A backslash before rest has a meaning.
fn starts_sequence(rest: &[u8], syntax: Syntax) -> bool {
    if syntax == Syntax::SingleQuoted {
        return rest.first() == Some(&b'\'');
    }
    match rest {
        b"" | b"\n" => true,
        [
            b'e' | b'f' | b'n' | b'r' | b't' | b'v' | b'$' | b'0'..=b'7',
            ..,
        ] => true,
        [b'"', ..] => syntax == Syntax::DoubleQuoted,
        [b'`', ..] => syntax == Syntax::Shell,
        [b'x', digit, ..] => digit.is_ascii_hexdigit(),
        [b'u', b'{', ..] => true,
        _ => false,
    }
}
