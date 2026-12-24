use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes line breaks before a semicolon. With strategy
/// "new_line_for_chained_calls" the semicolon of a multi-line call chain goes on
/// its own line.
#[derive(Clone, Copy, Default)]
pub struct MultilineWhitespaceBeforeSemicolons {
    pub new_line_for_chained_calls: bool,
}

impl Fixer for MultilineWhitespaceBeforeSemicolons {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Semicolon\MultilineWhitespaceBeforeSemicolonsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Semicolon/MultilineWhitespaceBeforeSemicolonsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(strategy) = options.get("strategy").and_then(Value::as_str) {
            f.new_line_for_chained_calls = strategy == "new_line_for_chained_calls";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // like PHP-CS-Fixer, stops after as many tokens as there were, removed ones included
        let count = s.len();
        let mut removed = 0;
        let mut i = 1;
        while i < s.len() && i + removed < count {
            if s.is_keyword(Some(i), b"const") {
                i = (i + 1..s.len())
                    .find(|&j| s.is_punct(Some(j), b";"))
                    .unwrap_or(i)
                    + 1;
                continue;
            }
            if self.new_line_for_chained_calls
                && s.is_punct(Some(i), b";")
                && let Some(indent) = chain_indent(s, i)
            {
                if let Some((semicolon, cleared)) = move_to_new_line(s, i, &indent) {
                    i = semicolon;
                    removed += cleared;
                    changed = true;
                }
                i += 1;
                continue;
            }
            if !s.is_punct(Some(i), b";")
                || s.kind(i - 1) != Kind::Whitespace
                || !s.at(i - 1).has_newline()
            {
                i += 1;
                continue;
            }
            let follows_comment =
                i >= 2 && s.at(i - 2).is_comment() && matches!(s.at(i - 1).value[0], b'\n' | b'\r');
            if !follows_comment {
                s.remove_at(i - 1);
                removed += 1;
                changed = true;
                continue;
            }
            // the semicolon goes before the comment
            let code = s.prev_meaningful(i).filter(|&p| ends_value(s, p));
            if let Some(code) = code {
                let semicolon = s.at(i).clone();
                s.replace_range(i - 1, i, Vec::new());
                s.insert_at(code + 1, semicolon);
                removed += 2;
                changed = true;
            } else {
                i += 1;
            }
        }
        changed
    }
}

/// blink moves the semicolon behind the last such token, even into "$a['b']".
fn ends_value(s: &Stream, i: usize) -> bool {
    matches!(
        s.kind(i),
        Kind::Number | Kind::Ident | Kind::Variable | Kind::String
    ) || s.is_punct(Some(i), b")")
}

/// Indent of the first line of the call chain that the semicolon ends, when the
/// chain spans lines.
fn chain_indent(s: &Stream, semicolon: usize) -> Option<Vec<u8>> {
    let mut multiline = false;
    let mut index = semicolon;
    let mut prev = s.prev_meaningful(index);
    while let Some(p) = prev {
        if s.kind(p) == Kind::OpenTag
            || s.is_any_punct(Some(p), &[b";", b":", b"{", b"}"])
            || s.is_keyword(Some(p), b"else")
        {
            break;
        }
        index = p;
        prev = s.prev_meaningful(index);
        if s.is_any_punct(Some(index), &[b")", b"]"]) {
            prev = s.match_backward(index).or(prev);
        } else if s.is_any_punct(Some(index), &[b"->", b"?->", b"::"])
            && let Some(p) = prev
        {
            multiline |= (p..=index).any(|k| s.at(k).value.contains(&b'\n'));
        }
    }
    multiline.then(|| s.detect_indent(index))
}

/// Moves the semicolon at i behind the end of its line, on a line of its own;
/// gives its new place and how many tokens went away.
fn move_to_new_line(s: &mut Stream, i: usize, indent: &[u8]) -> Option<(usize, usize)> {
    let line = [b"\n", indent].concat();
    let before = s.at(i - 1);
    if before.kind == Kind::Whitespace && before.value == line {
        return None;
    }
    let mut at = i;
    let mut removed = 1;
    if before.kind == Kind::Whitespace {
        s.remove_at(i - 1);
        at -= 1;
        removed += 1;
    }
    s.remove_at(at);
    while at < s.len() {
        let t = s.at(at);
        if !t.is_trivia() || t.value.contains(&b'\n') {
            break;
        }
        at += 1;
    }
    s.insert_slice_at(
        at,
        vec![
            Token::new(Kind::Whitespace, line),
            Token::new(Kind::Punct, ";"),
        ],
    );
    Some((at + 1, removed))
}
