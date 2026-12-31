use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Keeps the line breaks before a namespace declaration between the two
/// limits: exactly one blank line by default.
#[derive(Clone, Copy)]
pub struct BlankLinesBeforeNamespace {
    pub min_line_breaks: i64,
    pub max_line_breaks: i64,
}

impl Default for BlankLinesBeforeNamespace {
    fn default() -> Self {
        BlankLinesBeforeNamespace {
            min_line_breaks: 2,
            max_line_breaks: 2,
        }
    }
}

/// The number at key, cut to a whole one.
fn int_option(options: &Value, key: &str) -> Option<i64> {
    match options.get(key)? {
        Value::Number(n) => n.parse::<f64>().ok().map(|n| n as i64),
        _ => None,
    }
}

impl Fixer for BlankLinesBeforeNamespace {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\NamespaceNotation\BlankLinesBeforeNamespaceFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}NamespaceNotation/BlankLinesBeforeNamespaceFixer.php")
    }

    fn priority(&self) -> i32 {
        -31
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(n) = int_option(options, "min_line_breaks") {
            f.min_line_breaks = n;
        }
        if let Some(n) = int_option(options, "max_line_breaks") {
            f.max_line_breaks = n;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        // 0 stands for the default, as in blink
        let limit = |n: i64| if n == 0 { 2 } else { n };
        let (min, max) = (limit(self.min_line_breaks), limit(self.max_line_breaks));
        fix_namespaces(s, min.max(0) as usize, max.max(0) as usize)
    }
}

pub(super) fn fix_namespaces(s: &mut Stream, min: usize, max: usize) -> bool {
    s.fold_tag_space();
    let mut changed = false;
    for i in (1..s.len()).rev() {
        if s.is_keyword(Some(i), b"namespace")
            && !s.is_member_name(i)
            && !s.is_punct(s.next_non_whitespace(i), b"\\")
        {
            changed |= fix_lines_before(s, i, min, max);
        }
    }
    s.unfold_tag_space();
    changed
}

fn fix_lines_before(s: &mut Stream, namespace: usize, min: usize, max: usize) -> bool {
    let line_breaks = |i: usize| s.at(i).value.iter().filter(|&&c| c == b'\n').count();
    let space = Some(namespace - 1).filter(|&i| s.kind(i) == Kind::Whitespace);
    let tag = match space {
        Some(i) => i.checked_sub(1),
        None => Some(namespace - 1),
    }
    .filter(|&i| s.kind(i) == Kind::OpenTag);
    let breaks = space.map_or(0, line_breaks) + tag.map_or(0, line_breaks);
    if (min..=max).contains(&breaks) {
        return false;
    }
    let mut count = if breaks >= max { max } else { breaks.max(min) };
    if let Some(tag) = tag {
        s.set_value(tag, [s.at(tag).value.trim_ascii_end(), b"\n"].concat());
        count -= 1;
    }
    let line_breaks = vec![b'\n'; count];
    match space {
        Some(space) if count == 0 => s.remove_at(space),
        Some(space) => {
            let v = &s.at(space).value;
            let indent = v
                .iter()
                .rposition(|&c| c == b'\n')
                .map_or(v.len(), |p| p + 1);
            let v = [&line_breaks, &v[indent..]].concat();
            s.set_value(space, v);
        }
        None if count == 0 => {}
        None => s.insert_at(namespace, Token::new(Kind::Whitespace, line_breaks)),
    }
    true
}
