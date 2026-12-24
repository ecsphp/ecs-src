use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Writes the echo tag in full: "<?= $a ?>" -> "<?php echo $a ?>", or with the
/// format "short" the other way.
#[derive(Clone, Copy)]
pub struct EchoTagSyntax {
    pub short: bool,
    /// "print" instead of "echo" in the long format
    pub print: bool,
    pub shorten_simple_statements_only: bool,
}

impl Default for EchoTagSyntax {
    fn default() -> Self {
        EchoTagSyntax {
            short: false,
            print: false,
            shorten_simple_statements_only: true,
        }
    }
}

impl Fixer for EchoTagSyntax {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpTag\EchoTagSyntaxFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpTag/EchoTagSyntaxFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        match options.get("format").and_then(Value::as_str) {
            Some("short") => f.short = true,
            Some("long") => f.short = false,
            _ => {}
        }
        match options.get("long_function").and_then(Value::as_str) {
            Some("print") => f.print = true,
            Some("echo") => f.print = false,
            _ => {}
        }
        let option = options.get("shorten_simple_statements_only");
        if let Some(v) = option.and_then(Value::as_bool) {
            f.shorten_simple_statements_only = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.short {
            return shorten(s, self.shorten_simple_statements_only);
        }
        let function: &[u8] = if self.print { b"print" } else { b"echo" };
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if !s.at(i).is(Kind::OpenTag, b"<?=") {
                continue;
            }
            let mut tag = vec![
                Token::new(Kind::OpenTag, b"<?php"),
                Token::new(Kind::Whitespace, b" "),
                Token::new(Kind::Keyword, function),
            ];
            if i + 1 >= s.len() || s.kind(i + 1) != Kind::Whitespace {
                tag.push(Token::new(Kind::Whitespace, b" "));
            }
            s.replace_range(i, i, tag);
            changed = true;
        }
        changed
    }
}

/// "<?php echo $a ?>" -> "<?= $a ?>"
fn shorten(s: &mut Stream, simple_only: bool) -> bool {
    let mut changed = false;
    let mut i = 0;
    while i < s.len() {
        if s.kind(i) != Kind::OpenTag || s.at(i).value == b"<?=" {
            i += 1;
            continue;
        }
        let Some(echo) = s.next_meaningful(i) else {
            break;
        };
        if !s.is_any_keyword(Some(echo), &[b"echo", b"print"])
            || (simple_only && is_complex(s, echo + 1))
        {
            i = echo + 1;
            continue;
        }
        s.set_value(i, b"<?=");
        if s.kind(i + 1) == Kind::Whitespace {
            s.clear(i + 1);
        }
        // the line break ends a line comment before the echo
        let is_filled = |j: &usize| !s.at(*j).value.is_empty();
        let space = (0..echo).rev().find(is_filled);
        let before = space.and_then(|space| (0..space).rev().find(is_filled));
        let after_line_comment =
            before.is_some_and(|b| s.kind(b) == Kind::Comment && !s.at(b).value.ends_with(b"*/"));
        if let Some(space) = space.filter(|&j| s.kind(j) == Kind::Whitespace)
            && !after_line_comment
        {
            s.clear(space);
        }
        s.clear_and_merge_space(echo);
        changed = true;
        i += 1;
    }
    s.clear_empty_tokens();
    changed
}

/// The tag has code after a semicolon, from the index start on.
fn is_complex(s: &Stream, start: usize) -> bool {
    let mut has_semicolon = false;
    for i in start..s.len() {
        if s.kind(i) == Kind::CloseTag {
            return false;
        }
        if s.at(i).value == b";" {
            has_semicolon = true;
        } else if has_semicolon && s.kind(i) != Kind::Whitespace {
            return true;
        }
    }
    false
}
