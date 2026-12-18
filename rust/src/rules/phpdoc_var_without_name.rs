use crate::docblock::Docblock;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::{is_space, trim_space};
use crate::token::Kind;

/// Removes the variable name from the @var of a property: "@var int $x" -> "@var int".
pub struct PhpdocVarWithoutName;

impl Fixer for PhpdocVarWithoutName {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocVarWithoutNameFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocVarWithoutNameFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::DocComment || !documents_property(s, i) {
                continue;
            }
            let Some(mut doc) = Docblock::parse(&s.at(i).value) else {
                continue;
            };
            // the "$name" of an array shape is not told apart
            if doc
                .lines
                .iter()
                .any(|line| line.content.iter().any(|c| matches!(c, b'{' | b'}')))
            {
                continue;
            }
            let mut renamed = false;
            for line in doc
                .lines
                .iter_mut()
                .filter(|line| is_var_tag(trim_space(&line.content)))
            {
                let content = without_names(&line.content);
                renamed |= content != line.content;
                line.content = content;
            }
            if renamed {
                s.set_value(i, doc.render());
                changed = true;
            }
        }
        changed
    }
}

fn documents_property(s: &Stream, doc: usize) -> bool {
    let mut next = s.next_meaningful(doc);
    if let Some(n) = next
        && s.is_keyword(next, b"static")
    {
        next = s.next_meaningful(n);
    }
    next.is_some_and(|n| {
        s.is_property_modifier(n) && !s.is_keyword(next, b"static") && !is_promoted_visibility(s, n)
    })
}

/// ConstructorPromotionTransformer: the visibility of a constructor parameter.
/// Asymmetric visibility and readonly do not count.
fn is_promoted_visibility(s: &Stream, i: usize) -> bool {
    if ![&b"public"[..], b"protected", b"private"]
        .iter()
        .any(|word| s.is_keyword(Some(i), word))
        || s.is_punct(s.next_meaningful(i), b"(")
    {
        return false;
    }
    let name = s
        .enclosing_parameter_list(i)
        .and_then(|open| s.prev_meaningful(open));
    name.is_some_and(|n| {
        s.kind(n) == Kind::Ident
            && s.at(n).value.eq_ignore_ascii_case(b"__construct")
            && s.is_keyword(s.prev_meaningful(n), b"function")
    })
}

fn is_var_tag(line: &[u8]) -> bool {
    [&b"@var"[..], b"@type"].iter().any(|tag| {
        line.get(..tag.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(tag))
            && line.get(tag.len()).is_none_or(|&c| is_space(c))
    })
}

/// Drops every " $name" but " $this".
fn without_names(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        let len = v[i..].strip_prefix(b" $").map_or(0, name_len);
        let end = i + 2 + len;
        if len == 0 {
            out.push(v[i]);
            i += 1;
            continue;
        }
        if &v[i..end] == b" $this" {
            out.extend_from_slice(b" $this");
        }
        i = end;
    }
    out
}

/// Length of the name v starts with: [A-Za-z0-9_] and U+0080 to U+00FF.
fn name_len(v: &[u8]) -> usize {
    let mut len = 0;
    while let Some(&c) = v.get(len) {
        if c == b'_' || c.is_ascii_alphabetic() || (len > 0 && c.is_ascii_digit()) {
            len += 1;
        } else if matches!(c, 0xc2 | 0xc3) && v.get(len + 1).is_some_and(|c| c & 0xc0 == 0x80) {
            len += 2;
        } else {
            break;
        }
    }
    len
}
