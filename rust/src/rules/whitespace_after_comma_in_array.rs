use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts a space after a comma in a short array: "[1,2]" -> "[1, 2]". With
/// ensure_single_space more spaces or tabs become one space too.
#[derive(Clone, Copy, Default)]
pub struct WhitespaceAfterCommaInArray {
    pub ensure_single_space: bool,
}

impl Fixer for WhitespaceAfterCommaInArray {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ArrayNotation\WhitespaceAfterCommaInArrayFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ArrayNotation/WhitespaceAfterCommaInArrayFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("ensure_single_space").and_then(Value::as_bool) {
            f.ensure_single_space = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut stack: Vec<Frame> = Vec::new();
        let mut i = 0;
        while i < s.len() {
            let t = s.at(i);
            if t.kind != Kind::Punct {
                if matches!(t.kind, Kind::Keyword | Kind::Ident)
                    && t.value.eq_ignore_ascii_case(b"as")
                    && let Some(top) = stack.last_mut()
                {
                    top.seen_as = true;
                }
                i += 1;
                continue;
            }
            match t.value.as_slice() {
                b"[" => {
                    let is_array = !is_destructuring(s, i, stack.last());
                    stack.push(Frame {
                        open: i,
                        seen_as: false,
                        is_array,
                    });
                }
                b"(" | b"{" => stack.push(Frame {
                    open: i,
                    seen_as: false,
                    is_array: false,
                }),
                b")" | b"]" | b"}" => {
                    stack.pop();
                }
                b"," if self.ensure_single_space
                    && stack.last().is_some_and(|top| top.is_array)
                    && i + 1 < s.len()
                    && s.kind(i + 1) == Kind::Whitespace =>
                {
                    let is_comment = |j: usize| {
                        j < s.len() && matches!(s.kind(j), Kind::Comment | Kind::DocComment)
                    };
                    if s.at(i + 1).value != b" "
                        && is_horizontal(s, i + 1)
                        && (!is_comment(i + 2) || is_horizontal(s, i + 3))
                    {
                        s.set_value(i + 1, b" ");
                        changed = true;
                    }
                }
                b"," if stack.last().is_some_and(|top| top.is_array)
                    && i + 1 < s.len()
                    && s.kind(i + 1) != Kind::Whitespace
                    && !s.is_punct(Some(i + 1), b"]") =>
                {
                    s.insert_at(i + 1, Token::new(Kind::Whitespace, b" "));
                    changed = true;
                }
                _ => {}
            }
            i += 1;
        }
        changed
    }
}

/// Spaces and tabs only.
fn is_horizontal(s: &Stream, i: usize) -> bool {
    i < s.len()
        && s.kind(i) == Kind::Whitespace
        && !s.at(i).value.is_empty()
        && s.at(i).value.iter().all(|b| matches!(b, b' ' | b'\t'))
}

/// An unclosed bracket.
struct Frame {
    open: usize,
    /// An "as" stands directly inside it.
    seen_as: bool,
    is_array: bool,
}

/// The "[" at i is a target like "[$a, $b] = ...", in a foreach head, or nested
/// in one.
fn is_destructuring(s: &Stream, i: usize, top: Option<&Frame>) -> bool {
    if let Some(top) = top
        && s.is_punct(Some(top.open), b"[")
        && !top.is_array
    {
        return true;
    }
    let Some(close) = s.match_forward(i) else {
        return false;
    };
    if s.is_punct(s.next_non_whitespace(close), b"=") {
        return true;
    }
    top.is_some_and(|top| {
        top.seen_as
            && s.is_punct(Some(top.open), b"(")
            && s.prev_meaningful(top.open)
                .is_some_and(|p| s.at(p).value.eq_ignore_ascii_case(b"foreach"))
    })
}
