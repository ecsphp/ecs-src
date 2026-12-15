use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::text::is_space;
use crate::token::Kind;

/// Puts the type before the name: "@var $x int" -> "@var int $x".
pub struct PhpdocVarAnnotationCorrectOrder;

impl Fixer for PhpdocVarAnnotationCorrectOrder {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Phpdoc\PhpdocVarAnnotationCorrectOrderFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Phpdoc/PhpdocVarAnnotationCorrectOrderFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            let t = s.at(i);
            if t.kind != Kind::DocComment || !t.value.contains(&b'$') {
                continue;
            }
            let v = reorder(&t.value);
            if v != t.value {
                s.set_value(i, v);
                changed = true;
            }
        }
        changed
    }
}

fn reorder(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    let mut i = 0;
    while i < v.len() {
        if v[i] == b'@'
            && let Some([name, blanks, ty, end]) = swapped(v, i)
        {
            for part in [i..name, ty..end, blanks..ty, name..blanks, end..end + 1] {
                out.extend_from_slice(&v[part]);
            }
            i = end + 1;
        } else {
            out.push(v[i]);
            i += 1;
        }
    }
    out
}

/// Matches (@(?:type|var)\s*)(\$\S+)(\h+)([^$](?:[^<\s]|<[^>]*>)*)(\s|\*) at i and
/// returns where the name, the blanks, the type and the last group start.
fn swapped(v: &[u8], i: usize) -> Option<[usize; 4]> {
    let run = |from: usize, accepts: fn(u8) -> bool| {
        v[from..].iter().take_while(|&&c| accepts(c)).count()
    };
    let tag = [&b"@type"[..], b"@var"].into_iter().find(|tag| {
        v[i..]
            .get(..tag.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(tag))
    })?;
    let name = i + tag.len() + run(i + tag.len(), is_space);
    let name_len = run(name, |c| !is_space(c));
    if v.get(name) != Some(&b'$') || name_len < 2 {
        return None;
    }
    let blanks = name + name_len;
    let blanks_len = run(blanks, |c| matches!(c, b' ' | b'\t'));
    // as the pattern backtracks, a type can also start with one of the blanks
    (blanks + 1..=blanks + blanks_len)
        .rev()
        .find_map(|ty| Some([name, blanks, ty, type_end(v, ty)?]))
}

fn type_end(v: &[u8], ty: usize) -> Option<usize> {
    if matches!(v.get(ty), None | Some(b'$')) {
        return None;
    }
    let mut ends = vec![ty + 1];
    let mut at = ty + 1;
    while let Some(&c) = v.get(at) {
        at = match c {
            b'<' => match v[at..].iter().position(|&c| c == b'>') {
                Some(len) => at + len + 1,
                None => break,
            },
            _ if is_space(c) => break,
            _ => at + 1,
        };
        ends.push(at);
    }
    ends.into_iter()
        .rev()
        .find(|&end| v.get(end).is_some_and(|&c| c == b'*' || is_space(c)))
}
