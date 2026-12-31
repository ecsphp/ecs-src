use crate::doc_comments::is_doc;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::stream::Stream;

/// Puts a doc comment with one tag and no description on one line.
pub struct RequireOneLineDocComment;

impl Fixer for RequireOneLineDocComment {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\RequireOneLineDocCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/RequireOneLineDocCommentSniff.php")
    }

    fn priority(&self) -> i32 {
        -1
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            changed |= is_doc(s.at(i)) && join_lines(s, i);
        }
        changed
    }
}

pub(super) fn join_lines(s: &mut Stream, i: usize) -> bool {
    let Some(fixed) = one_line(&s.at(i).value).filter(|fixed| *fixed != s.at(i).value) else {
        return false;
    };
    s.set_value(i, fixed);
    true
}

fn one_line(doc: &[u8]) -> Option<Vec<u8>> {
    let is_star = |c: &u8| *c == b'*';
    let body = doc.strip_prefix(b"/")?.strip_suffix(b"/")?;
    let open = 1 + body.iter().take_while(|c| is_star(c)).count();
    let close = body.iter().rposition(|c| !is_star(c))? + 2;
    let inner = doc.get(open..close)?;
    let lines: Vec<&[u8]> = inner.split(|&c| c == b'\n').collect();
    let last = lines.len() - 1;
    let is_blank = |line: &&[u8]| without_star(line).trim_ascii().is_empty();
    let blank = lines[1..]
        .iter()
        .take(last.saturating_sub(1))
        .filter(|line| is_blank(line));
    if last == 0 || last - blank.count() > 2 {
        return None;
    }
    let Some(first_text) = lines.iter().position(|line| !is_blank(line)) else {
        return Some([&doc[..open], &doc[close..]].concat());
    };
    let last_text = lines.iter().rposition(|line| !is_blank(line))?;
    if !without_star(lines[first_text])
        .trim_ascii()
        .starts_with(b"@")
    {
        return None;
    }
    let mut text: Vec<&[u8]> = lines[first_text..=last_text].to_vec();
    text[0] = without_star(text[0]).trim_ascii_start();
    // the line break of the last line goes away as a whole
    if let Some(last) = text.last_mut() {
        *last = last.strip_suffix(b"\r").unwrap_or(last);
    }
    let text = text.join(&b'\n');
    // a tag alone loses a tab after it too
    let tag = text.trim_ascii_end();
    let end = match tag.iter().any(u8::is_ascii_whitespace) {
        true => text.iter().rposition(|&c| c != b' ').map_or(0, |p| p + 1),
        false => tag.len(),
    };
    Some([&doc[..open], b" ", &text[..end], b" ", &doc[close..]].concat())
}

/// The line without what is before and in its star.
fn without_star(line: &[u8]) -> &[u8] {
    let text = line.trim_ascii_start();
    text.strip_prefix(b"*").unwrap_or(text)
}
