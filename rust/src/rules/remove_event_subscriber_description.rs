use crate::fixer::{Fixer, SYMPLIFY_SOURCE_BASE};
use crate::stream::Stream;
use crate::tagged_comments::{function_name_after, is_block_comment, is_empty_comment};
use crate::token::{Kind, Token};

/// Removes "Foo bar event" above the public method onFooBar().
pub struct RemoveEventSubscriberDescription;

impl Fixer for RemoveEventSubscriberDescription {
    fn name(&self) -> &'static str {
        r"Symplify\CodingStandard\Fixer\Annotation\RemoveEventSubscriberDescriptionFixer"
    }

    fn source_url(&self) -> String {
        format!("{SYMPLIFY_SOURCE_BASE}Annotation/RemoveEventSubscriberDescriptionFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (0..s.len()).rev() {
            if !s.at(i).is_comment() || !is_above_public(s, i) {
                continue;
            }
            let Some(method) = function_name_after(s, i).map(method_words) else {
                continue;
            };
            let lines: Vec<&[u8]> = s.at(i).value.split(|&c| c == b'\n').collect();
            let mut kept = lines.clone();
            kept.retain(|line| !describes_event(line, &method));
            if kept.len() == lines.len() {
                continue;
            }
            let v = kept.join(&b"\n"[..]);
            if is_empty_comment(&v) {
                s.remove_at(i);
            } else if is_block_comment(&v) {
                s.set(i, Token::new(Kind::DocComment, v));
            } else {
                continue;
            }
            changed = true;
        }
        changed
    }
}

fn is_above_public(s: &Stream, i: usize) -> bool {
    (i + 1..s.len())
        .find(|&j| s.is_any_keyword(Some(j), &[b"function", b"private", b"protected"]))
        .is_some_and(|j| s.is_keyword(Some(j), b"function"))
}

fn describes_event(line: &[u8], method: &[Vec<u8>]) -> bool {
    let all = words(line);
    let described: Vec<Vec<u8>> = all.iter().filter(|w| *w != b"event").cloned().collect();
    described.len() < all.len() && !described.is_empty() && described == method
}

fn method_words(name: &[u8]) -> Vec<Vec<u8>> {
    let mut words = words(name);
    words.retain(|word| word != b"on");
    words
}

/// The words in lowercase, sorted. Camel case makes several.
fn words(v: &[u8]) -> Vec<Vec<u8>> {
    let mut words: Vec<Vec<u8>> = Vec::new();
    let mut before = b' ';
    for &c in v {
        if c.is_ascii_alphabetic() {
            let starts = !before.is_ascii_alphabetic()
                || (before.is_ascii_lowercase() && c.is_ascii_uppercase());
            if starts {
                words.push(Vec::new());
            }
            if let Some(word) = words.last_mut() {
                word.push(c.to_ascii_lowercase());
            }
        }
        before = c;
    }
    words.sort();
    words
}
