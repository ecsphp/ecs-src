use super::blank_line_between_import_groups::{Import, ImportKind, namespace_imports};
use crate::array_items::ensure_whitespace;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::with_options::with_options;

/// Sorts imports by name, whether they are of classes, functions or constants.
pub struct OrderedImports;

impl Fixer for OrderedImports {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Import\OrderedImportsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Import/OrderedImportsFixer.php")
    }

    fn priority(&self) -> i32 {
        -30
    }

    /// Without options it mixes the kinds of imports, against PSR-12.
    fn is_opposite(&self) -> bool {
        true
    }

    /// "sort_algorithm": "alpha", "length" or "none"; "imports_order": the
    /// kinds in order, of "class", "function" and "const", or null to mix
    /// them; "case_sensitive": a bool.
    fn with_config(&self, config: &Value) -> Option<Box<dyn Fixer>> {
        let mut o = DEFAULT;
        match config.get("sort_algorithm").and_then(Value::as_str) {
            Some("length") => o.algorithm = Algorithm::Length,
            Some("none") => o.algorithm = Algorithm::None,
            Some(_) => o.algorithm = Algorithm::Alpha,
            None => {}
        }
        match config.get("imports_order") {
            Some(Value::Null) => o.kinds = None,
            Some(Value::Array(kinds)) => {
                o.kinds = Some(
                    kinds
                        .iter()
                        .filter_map(Value::as_str)
                        .map(str::to_owned)
                        .collect(),
                );
            }
            _ => {}
        }
        if let Some(case_sensitive) = config.get("case_sensitive").and_then(Value::as_bool) {
            o.case_sensitive = case_sensitive;
        }
        with_options(OrderedImports, o, fix_with)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_with(&DEFAULT, s)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Algorithm {
    Alpha,
    Length,
    None,
}

struct Options {
    algorithm: Algorithm,
    /// The order of the kinds; None mixes them.
    kinds: Option<Vec<String>>,
    case_sensitive: bool,
}

const DEFAULT: Options = Options {
    algorithm: Algorithm::Alpha,
    kinds: None,
    case_sensitive: false,
};

fn fix_with(o: &Options, s: &mut Stream) -> bool {
    let mut changed = space_after_kinds(s);
    for uses in namespace_imports(s).iter().rev() {
        // imports with code between them are sorted apart
        for run in uses
            .chunk_by(|a, b| s.next_meaningful(a.end) == Some(b.start))
            .map(<[_]>::to_vec)
            .collect::<Vec<_>>()
            .iter()
            .rev()
        {
            changed |= sort_run(o, s, run);
        }
    }
    changed
}

/// One space after the "function" or "const" of an import.
fn space_after_kinds(s: &mut Stream) -> bool {
    let mut changed = false;
    for import in namespace_imports(s).concat().iter().rev() {
        if import.kind != ImportKind::Class
            && let Some(kind) = s.next_meaningful(import.start)
        {
            changed |= ensure_whitespace(s, kind + 1, 0, b" ");
        }
    }
    changed
}

fn sort_run(o: &Options, s: &mut Stream, run: &[Import]) -> bool {
    if run
        .iter()
        .any(|import| s.kind(import.end) == Kind::CloseTag)
    {
        return false;
    }
    let mut changed = false;
    let mut run = run.to_vec();
    if o.algorithm != Algorithm::None {
        for k in (0..run.len()).rev() {
            let count = s.len();
            changed |= sort_group(s, run[k]);
            let added = s.len() as isize - count as isize;
            run[k].end = run[k].end.wrapping_add_signed(added);
            for import in &mut run[k + 1..] {
                import.start = import.start.wrapping_add_signed(added);
                import.end = import.end.wrapping_add_signed(added);
            }
        }
    }
    let rank = |kind: ImportKind| {
        let kind = match kind {
            ImportKind::Class => "class",
            ImportKind::Function => "function",
            ImportKind::Const => "const",
        };
        o.kinds.as_ref().map_or(0, |kinds| {
            kinds.iter().position(|k| k == kind).unwrap_or(kinds.len())
        })
    };
    let run: Vec<Entry> = run
        .iter()
        .map(|&import| {
            let (name, length) = sort_name(s, import, o.case_sensitive);
            Entry {
                rank: rank(import.kind),
                length: if o.algorithm == Algorithm::Length {
                    length
                } else {
                    0
                },
                name: if o.algorithm == Algorithm::None {
                    Vec::new()
                } else {
                    name
                },
                start: import.start,
                end: import.end,
            }
        })
        .collect();
    sort(s, &run) || changed
}

struct Entry {
    rank: usize,
    length: usize,
    name: Vec<u8>,
    start: usize,
    end: usize,
}

/// Sorts the names inside the "{...}" of a group import. A comment goes after
/// its name.
fn sort_group(s: &mut Stream, import: Import) -> bool {
    let Some(open) = (import.start..import.end).find(|&i| s.is_punct(Some(i), b"{")) else {
        return false;
    };
    let Some(close) = s.match_forward(open).filter(|&close| close < import.end) else {
        return false;
    };
    let mut names: Vec<Vec<Token>> = Vec::new();
    let mut is_multi_line = false;
    let mut trailing_comma = false;
    for part in s.tokens()[open + 1..close].split(|t| t.is(Kind::Punct, b",")) {
        is_multi_line |= part
            .iter()
            .any(|t| t.kind == Kind::Whitespace && t.has_newline());
        let (comments, mut name): (Vec<Token>, Vec<Token>) =
            part.iter().cloned().partition(Token::is_comment);
        let is_space = |t: Option<&Token>| t.is_some_and(|t| t.kind == Kind::Whitespace);
        while is_space(name.first()) {
            name.remove(0);
        }
        while is_space(name.last()) {
            name.pop();
        }
        if name.is_empty() {
            trailing_comma = true;
            continue;
        }
        if !comments.is_empty() {
            name.push(Token::new(Kind::Whitespace, b" "));
            name.extend(comments);
        }
        names.push(name);
    }
    let code = |name: &[Token]| -> Vec<u8> { name.iter().flat_map(|t| t.value.to_vec()).collect() };
    let mut sorted = names.clone();
    sorted.sort_by_key(|name| code(name));
    if sorted
        .iter()
        .map(|n| code(n))
        .eq(names.iter().map(|n| code(n)))
    {
        return false;
    }
    let line_break = [b"\n", s.indent().as_bytes()].concat();
    let mut tokens = Vec::new();
    if is_multi_line {
        tokens.push(Token::new(Kind::Whitespace, line_break.clone()));
    }
    let count = sorted.len();
    for (n, name) in sorted.into_iter().enumerate() {
        tokens.extend(name);
        if n + 1 < count {
            tokens.push(Token::new(Kind::Punct, b","));
            let space = if is_multi_line {
                line_break.clone()
            } else {
                b" ".to_vec()
            };
            tokens.push(Token::new(Kind::Whitespace, space));
        } else if trailing_comma {
            tokens.push(Token::new(Kind::Punct, b","));
        }
    }
    if is_multi_line {
        tokens.push(Token::new(Kind::Whitespace, b"\n"));
    }
    s.replace_range(open + 1, close - 1, tokens);
    true
}

/// The name to compare, with "\\" as a space and without the "{" of a group,
/// and its length for the "length" algorithm.
fn sort_name(s: &Stream, import: Import, case_sensitive: bool) -> (Vec<u8>, usize) {
    let mut first = s.next_meaningful(import.start).unwrap_or(import.end);
    if import.kind != ImportKind::Class {
        first = s.next_non_whitespace(first).unwrap_or(import.end);
    }
    let name: Vec<u8> = s.tokens()[first..import.end]
        .iter()
        .filter(|t| !t.is_comment())
        .flat_map(|t| t.value.iter().copied())
        .collect();
    let name = name.trim_ascii();
    let length = name.len()
        + match import.kind {
            ImportKind::Class => 0,
            ImportKind::Function => 9,
            ImportKind::Const => 6,
        };
    let name = name
        .iter()
        .filter(|&&c| c != b'{')
        .map(|&c| if c == b'\\' { b' ' } else { c })
        .map(|c| {
            if case_sensitive {
                c
            } else {
                c.to_ascii_lowercase()
            }
        })
        .collect();
    (name, length)
}

/// Comments and whitespace between the imports stay where they are.
fn sort(s: &mut Stream, run: &[Entry]) -> bool {
    let mut sorted: Vec<&Entry> = run.iter().collect();
    sorted.sort_by(|a, b| (a.rank, a.length, &a.name).cmp(&(b.rank, b.length, &b.name)));
    let mut tokens: Vec<Token> = Vec::new();
    for (n, import) in sorted.iter().enumerate() {
        if n > 0 {
            tokens.extend_from_slice(&s.tokens()[run[n - 1].end + 1..run[n].start]);
        }
        tokens.extend_from_slice(&s.tokens()[import.start..=import.end]);
    }
    let (first, last) = (run[0].start, run[run.len() - 1].end);
    let is_sorted = s.tokens()[first..=last]
        .iter()
        .map(|t| &t.value)
        .eq(tokens.iter().map(|t| &t.value));
    if !is_sorted {
        s.replace_range(first, last, tokens);
    }
    !is_sorted
}
