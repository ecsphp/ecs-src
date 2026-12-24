use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Kind;

/// Removes the braces of a free block and of a group import of one name:
/// "use A\{B};" -> "use A\B;". With namespaces also those of the only
/// namespace of a file.
#[derive(Clone, Copy, Default)]
pub struct NoUnneededBraces {
    pub namespaces: bool,
}

impl Fixer for NoUnneededBraces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\NoUnneededBracesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/NoUnneededBracesFixer.php")
    }

    fn priority(&self) -> i32 {
        40
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        if let Some(v) = options.get("namespaces").and_then(Value::as_bool) {
            f.namespaces = v;
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in (1..s.len()).rev() {
            if s.is_punct(Some(i), b"{")
                && let Some(prev) = s.prev_meaningful(i)
                && let Some(close) = s.match_forward(i)
                && (follows_statement(s, prev)
                    || (s.is_punct(Some(prev), b"\\") && holds_one_name(s, i, close)))
            {
                s.remove_at(close);
                s.remove_at(i);
                changed = true;
            }
        }
        changed | (self.namespaces && fix_namespace_block(s))
    }
}

/// "namespace Foo { ... }" over the rest of the file -> "namespace Foo; ...".
fn fix_namespace_block(s: &mut Stream) -> bool {
    let is_namespace = |&i: &usize| {
        matches!(s.kind(i), Kind::Keyword | Kind::Ident)
            && s.at(i).value.eq_ignore_ascii_case(b"namespace")
    };
    let mut namespaces = (0..s.len()).filter(is_namespace);
    let (Some(namespace), None) = (namespaces.next(), namespaces.next()) else {
        return false;
    };
    let mut open = s.next_meaningful(namespace);
    let mut is_named = false;
    while let Some(i) = open.filter(|&i| s.kind(i) == Kind::Ident || s.is_punct(Some(i), b"\\")) {
        is_named = true;
        open = s.next_meaningful(i);
    }
    let Some(open) = open.filter(|_| is_named && s.is_punct(open, b"{")) else {
        return false;
    };
    let Some(close) = s.match_forward(open) else {
        return false;
    };
    if let Some(after) = s.next_meaningful(close)
        && (s.kind(after) != Kind::CloseTag || s.next_meaningful(after).is_some())
    {
        return false;
    }
    s.remove_at(close);
    let is_space = |s: &Stream, i: usize| i < s.len() && s.kind(i) == Kind::Whitespace;
    if close > 0 && is_space(s, close) && is_space(s, close - 1) {
        let merged = [s.at(close - 1).value.as_slice(), &s.at(close).value].concat();
        s.set_value(close - 1, merged);
        s.remove_at(close);
    }
    s.set_value(open, b";");
    if open > 1
        && s.kind(open - 1) == Kind::Whitespace
        && s.at(open - 1)
            .value
            .iter()
            .all(|c| matches!(c, b' ' | b'\t'))
        && !matches!(s.kind(open - 2), Kind::Comment | Kind::DocComment)
    {
        s.remove_at(open - 1);
    }
    true
}

fn follows_statement(s: &Stream, prev: usize) -> bool {
    let t = s.at(prev);
    t.kind == Kind::OpenTag
        || (t.kind == Kind::Punct && matches!(t.value.as_slice(), b"{" | b"}" | b":" | b";"))
}

fn holds_one_name(s: &Stream, open: usize, close: usize) -> bool {
    !(open + 1..close).any(|j| {
        s.is_punct(Some(j), b",") || (s.kind(j) == Kind::Whitespace && s.at(j).has_newline())
    })
}
