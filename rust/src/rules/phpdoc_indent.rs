use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Aligns a docblock to the code it documents.
pub struct PhpdocIndent;

impl Fixer for PhpdocIndent {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocIndentFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocIndentFixer.php")
    }

    fn priority(&self) -> i32 {
        20
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (1..s.len()).rev() {
            if s.kind(i) != Kind::DocComment || is_inline(s, i) {
                continue;
            }
            let Some(next) = s.next_meaningful(i).filter(|&n| s.at(n).value != b"}") else {
                continue;
            };
            let indent = if s.kind(next - 1) == Kind::Whitespace {
                let v = &s.at(next - 1).value;
                let line_start = v.iter().rposition(|&c| matches!(c, b'\n' | b'\r'));
                line_start.map_or(Vec::new(), |at| v[at + 1..].to_vec())
            } else {
                Vec::new()
            };
            let doc = indent_lines(&s.at(i).value, &indent);
            if s.at(i).value != doc {
                s.set_value(i, doc);
                changed = true;
            }
            if s.kind(i - 1) != Kind::Whitespace {
                if !indent.is_empty() {
                    s.insert_at(i, Token::new(Kind::Whitespace, indent));
                    changed = true;
                }
                continue;
            }
            let v = &s.at(i - 1).value;
            let len = v.iter().rposition(|c| !is_blank(c)).map_or(0, |p| p + 1);
            let space = [&v[..len], &indent].concat();
            if s.at(i - 1).value == space {
                continue;
            }
            if space.is_empty() {
                s.remove_at(i - 1);
            } else {
                s.set_value(i - 1, space);
            }
            changed = true;
        }
        changed
    }
}

/// The docblock at i is right after the opening tag, or after other code on its line.
fn is_inline(s: &Stream, i: usize) -> bool {
    if s.kind(i - 1) != Kind::Whitespace {
        return s.kind(i - 1) == Kind::OpenTag
            || s.is_any_punct(Some(i - 1), &[b";", b",", b"{", b"("]);
    }
    if i > 1 && s.kind(i - 2) == Kind::OpenTag {
        return s.space_after_tag(i - 1).is_empty();
    }
    s.at(i - 1).value.iter().all(is_blank)
}

fn is_blank(c: &u8) -> bool {
    matches!(c, b' ' | b'\t')
}

fn indent_lines(doc: &[u8], indent: &[u8]) -> Vec<u8> {
    let mut lines = doc.split(|&c| c == b'\n');
    let mut out = lines.next().unwrap_or_default().to_vec();
    for line in lines {
        out.push(b'\n');
        let content = &line[line.iter().take_while(|c| is_blank(c)).count()..];
        if content.starts_with(b"*") {
            out.extend_from_slice(indent);
            out.push(b' ');
            out.extend_from_slice(content);
        } else {
            out.extend_from_slice(line);
        }
    }
    out
}
