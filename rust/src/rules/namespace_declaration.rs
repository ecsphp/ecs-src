use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::function_body::file_line_break;
use crate::stream::Stream;
use crate::token::{Kind, Part, Token};

/// Leaves one blank line after a namespace declaration.
pub struct NamespaceDeclaration;

impl Fixer for NamespaceDeclaration {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Namespaces\NamespaceDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/Namespaces/NamespaceDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0.. {
            if i >= s.len() {
                break;
            }
            if s.is_keyword(Some(i), b"namespace")
                && let Some(end) = statement_end(s, i)
            {
                changed |= set_blank_line_after(s, end);
            }
        }
        changed
    }
}

/// The ";" or the "}" of the namespace, or the last code before a PHP tag.
fn statement_end(s: &Stream, namespace: usize) -> Option<usize> {
    let mut last = namespace;
    for i in namespace + 1..s.len() {
        if s.is_punct(Some(i), b";") {
            return Some(i);
        }
        if s.is_punct(Some(i), b"{") {
            return s.match_forward(i);
        }
        if matches!(s.kind(i), Kind::OpenTag | Kind::CloseTag) {
            return Some(last);
        }
        if !s.at(i).is_trivia() {
            last = i;
        }
    }
    None
}

/// From the line after the statement to the next code, one line break remains.
fn set_blank_line_after(s: &mut Stream, end: usize) -> bool {
    let Some((first, offset)) = next_line_start(s, end) else {
        return false;
    };
    if s.kind(first) != Kind::Whitespace {
        // a line break here would change the text
        if is_text(s, first - 1) {
            return false;
        }
        let line_break = file_line_break(s);
        if s.kind(first - 1) == Kind::Whitespace {
            let value = [&s.at(first - 1).value, line_break].concat();
            s.set_value(first - 1, value);
        } else {
            s.insert_at(first, Token::new(Kind::Whitespace, line_break));
        }
        return true;
    }
    let Some(next) = s.next_non_whitespace(first) else {
        return false;
    };
    let mut gap = s.at(first).value[offset..].to_vec();
    for t in &s.tokens()[first + 1..next] {
        gap.extend_from_slice(&t.value);
    }
    let breaks = gap.iter().filter(|&&c| c == b'\n').count();
    if breaks == 1 {
        return false;
    }
    let rest = gap.iter().rposition(|&c| c == b'\n').map_or(0, |n| n + 1);
    let value = [
        &s.at(first).value[..offset],
        file_line_break(s),
        &gap[rest..],
    ]
    .concat();
    s.set_value(first, value);
    for i in (first + 1..next).rev() {
        s.remove_at(i);
    }
    true
}

/// The token, and the offset in it, that starts the line after the one end is on.
fn next_line_start(s: &Stream, end: usize) -> Option<(usize, usize)> {
    for i in end + 1..s.len() {
        let Some(n) = s.at(i).value.iter().position(|&c| c == b'\n') else {
            continue;
        };
        if s.kind(i) == Kind::Whitespace && n + 1 < s.at(i).value.len() {
            return Some((i, n + 1));
        }
        return (i + 1 < s.len()).then_some((i + 1, 0));
    }
    None
}

/// Inline HTML, or an interpolated string that goes on.
fn is_text(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    matches!(t.kind, Kind::InlineHtml | Kind::CloseTag)
        || t.kind == Kind::String && matches!(t.part, Part::Head | Part::Mid)
}
