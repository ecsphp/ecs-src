use crate::calls::punct;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

/// Replaces an empty loop body with a semicolon: "while (next()) {}" -> "while (next());",
/// or with the style "braces" the other way.
#[derive(Clone, Copy, Default)]
pub struct EmptyLoopBody {
    pub braces: bool,
}

impl Fixer for EmptyLoopBody {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\EmptyLoopBodyFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/EmptyLoopBodyFixer.php")
    }

    fn priority(&self) -> i32 {
        39
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(style) = options.get("style").and_then(Value::as_str) {
            f.braces = style == "braces";
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if self.braces {
                if let Some(semicolon) = semicolon_body(s, i) {
                    s.set_value(semicolon, b"{");
                    s.insert_at(semicolon + 1, punct(b"}"));
                    changed = true;
                }
            } else if let Some((open, close)) = empty_body(s, i) {
                s.set_value(open, b";");
                s.remove_and_merge_space(close);
                changed = true;
            }
        }
        changed
    }
}

/// The ")" of the header, when the keyword at i starts a loop.
fn header_end(s: &Stream, i: usize) -> Option<usize> {
    let is_loop = s.is_any_keyword(Some(i), &[b"for", b"foreach", b"while"]);
    if !is_loop || s.is_any_punct(s.prev_meaningful(i), &[b"->", b"?->", b"::"]) {
        return None;
    }
    let header = s
        .next_meaningful(i)
        .filter(|&n| s.is_punct(Some(n), b"("))?;
    s.match_forward(header)
}

/// The ";" that is the body of the loop at i, not the end of a do-while.
fn semicolon_body(s: &Stream, i: usize) -> Option<usize> {
    let close = header_end(s, i)?;
    if s.is_keyword(Some(i), b"while") && s.do_of_while(i).is_some() {
        return None;
    }
    s.next_meaningful(close)
        .filter(|&n| s.is_punct(Some(n), b";"))
}

/// The braces of the body, when the keyword at i starts a loop that does nothing.
fn empty_body(s: &Stream, i: usize) -> Option<(usize, usize)> {
    let open = s
        .next_meaningful(header_end(s, i)?)
        .filter(|&n| s.is_punct(Some(n), b"{"))?;
    // a comment in the body stays
    let close = s
        .next_non_whitespace(open)
        .filter(|&n| s.is_punct(Some(n), b"}"))?;
    Some((open, close))
}
