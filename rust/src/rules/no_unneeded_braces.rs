use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Removes the braces of a free block and of a group import of one name:
/// "use A\{B};" -> "use A\B;".
pub struct NoUnneededBraces;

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

    /// "namespaces": the braces of the only namespace of a file go too.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        match options.get("namespaces").and_then(Value::as_bool) {
            Some(true) => Some(Box::new(NoUnneededBracesInNamespaces)),
            _ => Some(Box::new(NoUnneededBraces)),
        }
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_braces(s)
    }
}

/// NoUnneededBraces with its option "namespaces":
/// "namespace Foo { ... }" -> "namespace Foo; ...".
struct NoUnneededBracesInNamespaces;

impl Fixer for NoUnneededBracesInNamespaces {
    fn name(&self) -> &'static str {
        NoUnneededBraces.name()
    }

    fn source_url(&self) -> String {
        NoUnneededBraces.source_url()
    }

    fn priority(&self) -> i32 {
        NoUnneededBraces.priority()
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let changed = fix_braces(s);
        fix_namespace(s) || changed
    }
}

fn fix_braces(s: &mut Stream) -> bool {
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
    changed
}

fn fix_namespace(s: &mut Stream) -> bool {
    let is_namespace = |i: &usize| {
        matches!(s.kind(*i), Kind::Keyword | Kind::Ident)
            && s.at(*i).value.eq_ignore_ascii_case(b"namespace")
    };
    let mut namespaces = (0..s.len()).filter(is_namespace);
    let (Some(namespace), None) = (namespaces.next(), namespaces.next()) else {
        return false;
    };
    let mut is_named = false;
    let mut open = s.next_meaningful(namespace);
    while let Some(i) = open
        && (s.kind(i) == Kind::Ident || s.is_punct(Some(i), b"\\"))
    {
        is_named = true;
        open = s.next_meaningful(i);
    }
    let Some(open) = open.filter(|&i| is_named && s.is_punct(Some(i), b"{")) else {
        return false;
    };
    let Some(close) = s.match_forward(open) else {
        return false;
    };
    // only a closing tag may follow
    if let Some(after) = s.next_meaningful(close)
        && (s.kind(after) != Kind::CloseTag || s.next_meaningful(after).is_some())
    {
        return false;
    }
    s.remove_at(close);
    if close < s.len() && s.kind(close) == Kind::Whitespace && s.kind(close - 1) == Kind::Whitespace
    {
        let mut joined = s.at(close - 1).value.to_vec();
        joined.extend_from_slice(&s.at(close).value);
        s.set_value(close - 1, joined);
        s.remove_at(close);
    }
    s.set(open, Token::new(Kind::Punct, ";"));
    if open > 1
        && s.kind(open - 1) == Kind::Whitespace
        && s.at(open - 1)
            .value
            .iter()
            .all(|c| matches!(c, b' ' | b'\t'))
        && !s.at(open - 2).is_comment()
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
