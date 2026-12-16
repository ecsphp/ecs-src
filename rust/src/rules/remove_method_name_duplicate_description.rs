use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{function_name_after, is_word, skip};
use crate::text::is_space;
use crate::token::{Kind, Token};

/// Removes a description that only repeats the name of the method.
pub struct RemoveMethodNameDuplicateDescription;

impl Fixer for RemoveMethodNameDuplicateDescription {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Annotation\RemoveMethodNameDuplicateDescriptionFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Annotation/RemoveMethodNameDuplicateDescriptionFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if !s.at(i).is_comment() {
                continue;
            }
            let Some(method) = function_name_after(s, i) else {
                break;
            };
            let method = method.to_ascii_lowercase();
            let lines: Vec<&[u8]> = s.at(i).value.split(|&c| c == b'\n').collect();
            let mut kept = lines.clone();
            kept.retain(|line| !repeats(line, &method));
            if kept.len() < lines.len() {
                let v = kept.join(&b"\n"[..]);
                s.set(i, Token::new(Kind::DocComment, v));
                changed = true;
            }
        }
        changed
    }
}

fn repeats(line: &[u8], method: &[u8]) -> bool {
    let line = without_articles(line);
    says(&line, method) || without_verb_ending(&line).is_some_and(|line| says(&line, method))
}

/// The line is the name, or both are a getter or setter of the same.
fn says(line: &[u8], method: &[u8]) -> bool {
    let mut text: Vec<u8> = line.iter().copied().filter(|&c| !is_space(c)).collect();
    text.make_ascii_lowercase();
    while let Some(b'.' | b'!') = text.last() {
        text.pop();
    }
    let text = &text[skip(&text, 0, |c| c == b'*')..];
    let accessed = |v: &[u8]| {
        let is_accessor = v.starts_with(b"get") || v.starts_with(b"set");
        (is_accessor && v.len() > 3).then(|| v[3..].to_vec())
    };
    text == method || accessed(text).is_some_and(|name| Some(name) == accessed(method))
}

/// Without the words "a", "an" and "the".
fn without_articles(line: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < line.len() {
        let end = skip(line, i, is_word).max(i + 1);
        let word = &line[i..end];
        let is_article = [&b"a"[..], b"an", b"the"]
            .iter()
            .any(|article| word.eq_ignore_ascii_case(article));
        if !is_article {
            out.extend_from_slice(word);
        }
        i = end;
    }
    out
}

/// "Returns name" -> "Return name"
fn without_verb_ending(line: &[u8]) -> Option<Vec<u8>> {
    let start = skip(line, 0, |c| c == b'*' || is_space(c));
    let end = skip(line, start, is_word);
    (end >= start + 2 && line[end - 1] == b's').then(|| [&line[..end - 1], &line[end..]].concat())
}
