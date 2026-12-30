use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Removes "{@inheritdoc}" where there is nothing to inherit from.
pub struct PhpdocNoUselessInheritdoc;

impl Fixer for PhpdocNoUselessInheritdoc {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocNoUselessInheritdocFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocNoUselessInheritdocFixer.php")
    }

    fn priority(&self) -> i32 {
        6
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut docs = Vec::new();
        let mut i = 0;
        while i < s.len() {
            if declares_class(s, i) {
                i = collect_docs(s, i, &mut docs);
            }
            i += 1;
        }
        let mut changed = false;
        for doc in docs.into_iter().rev() {
            changed |= remove_inheritdoc(s, doc);
        }
        changed
    }
}

fn declares_class(s: &Stream, i: usize) -> bool {
    s.is_any_keyword(Some(i), &[b"class", b"interface"]) && !s.is_punct(s.prev_meaningful(i), b"::")
}

/// Adds the docblocks of the class at i that inherit nothing. Returns its "}".
fn collect_docs(s: &Stream, i: usize, docs: &mut Vec<usize>) -> usize {
    let Some(open) = (i + 1..s.len()).find(|&j| s.is_punct(Some(j), b"{")) else {
        return i;
    };
    let Some(close) = s.match_forward(open) else {
        return i;
    };
    let mut inherits = (i..open).any(|j| s.is_any_keyword(Some(j), &[b"extends", b"implements"]));
    if !inherits {
        // a trait cannot document the class itself
        let before = s.prev_non_whitespace(i);
        docs.extend(before.filter(|&p| s.kind(p) == Kind::DocComment));
        inherits = s.is_keyword(Some(i), b"class") && uses_trait(s, open, close);
    }
    let mut j = open;
    while j < close {
        if s.is_keyword(Some(j), b"class") && declares_class(s, j) {
            j = collect_docs(s, j, docs);
        } else if !inherits && s.kind(j) == Kind::DocComment {
            docs.push(j);
        }
        j += 1;
    }
    close
}

fn uses_trait(s: &Stream, open: usize, close: usize) -> bool {
    let mut j = open + 1;
    while j < close {
        if s.is_keyword(Some(j), b"use") {
            return true;
        }
        if s.is_punct(Some(j), b"{") {
            j = s.match_forward(j).unwrap_or(j);
        }
        j += 1;
    }
    false
}

fn remove_inheritdoc(s: &mut Stream, i: usize) -> bool {
    let doc = without_inheritdoc(&s.at(i).value);
    let changed = s.at(i).value != doc;
    if changed {
        s.set_value(i, doc);
    }
    changed
}

/// Replaces the tag with a blank, and keeps what is in the "{...}" with it.
fn without_inheritdoc(doc: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < doc.len() {
        let Some(tag_end) = inheritdoc_end(doc, at) else {
            out.push(doc[at]);
            at += 1;
            continue;
        };
        out.push(b' ');
        let len = doc[tag_end..].iter().take_while(|&&c| c != b'}').count();
        out.extend_from_slice(&doc[tag_end..tag_end + len]);
        at = skip(doc, skip(doc, tag_end + len, b"}"), b" \t");
    }
    out
}

/// Where "{@inheritdoc", with the blanks around it, that starts at start ends.
fn inheritdoc_end(doc: &[u8], start: usize) -> Option<usize> {
    let mut at = skip(doc, start, b" \t");
    if doc.get(at) == Some(&b'@') {
        at = skip(doc, at + 1, b"{");
    } else {
        at = skip(doc, skip(doc, at, b"{"), b" \t");
        if doc.get(at) != Some(&b'@') {
            return None;
        }
        at += 1;
    }
    let tag = b"inheritdoc";
    at = skip(doc, at, b" \t");
    let end = at + tag.len();
    doc.get(at..end)
        .is_some_and(|word| word.eq_ignore_ascii_case(tag))
        .then(|| skip(doc, end, b" \t"))
}

fn skip(doc: &[u8], from: usize, chars: &[u8]) -> usize {
    from + doc[from..].iter().take_while(|c| chars.contains(c)).count()
}
