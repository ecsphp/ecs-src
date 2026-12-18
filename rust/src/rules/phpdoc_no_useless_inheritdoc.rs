use crate::docblock::Docblock;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::trim_space;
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

/// Removes the tag, and the docblock when nothing else is in it.
fn remove_inheritdoc(s: &mut Stream, i: usize) -> bool {
    let Some(mut doc) = Docblock::parse(&s.at(i).value) else {
        return false;
    };
    let count = doc.lines.len();
    doc.lines.retain(|line| {
        let content = trim_space(&line.content).to_ascii_lowercase();
        content != b"{@inheritdoc}" && content != b"@inheritdoc"
    });
    if doc.lines.len() == count {
        return false;
    }
    if !doc.lines.iter().all(|line| line.is_blank()) {
        s.set_value(i, doc.render());
        return true;
    }
    s.remove_at(i);
    if i > 0 && s.kind(i - 1) == Kind::Whitespace {
        s.remove_at(i - 1);
    }
    true
}
