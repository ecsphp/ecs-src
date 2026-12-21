use super::blank_line_between_import_groups::{ImportKind, import};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::Token;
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
    let mut changed = false;
    let mut i = 0;
    while i < s.len() {
        let mut run = import_run(s, i, o.case_sensitive);
        i = run.last().map_or(i, |import| import.end) + 1;
        if run.len() < 2 {
            continue;
        }
        let rank = |import: &Import| {
            let kind = match import.kind {
                ImportKind::Class => "class",
                ImportKind::Function => "function",
                ImportKind::Const => "const",
            };
            o.kinds.as_ref().map_or(0, |kinds| {
                kinds.iter().position(|k| k == kind).unwrap_or(kinds.len())
            })
        };
        for import in &mut run {
            import.rank = rank(import);
            if o.algorithm != Algorithm::Length {
                import.length = 0;
            }
            if o.algorithm == Algorithm::None {
                import.name.clear();
            }
        }
        changed |= sort(s, &run);
    }
    changed
}

struct Import {
    rank: usize,
    length: usize,
    name: Vec<u8>,
    kind: ImportKind,
    start: usize,
    end: usize,
}

/// The imports from i on that have only whitespace between them.
fn import_run(s: &Stream, i: usize, case_sensitive: bool) -> Vec<Import> {
    let mut run = Vec::new();
    let mut next = Some(i);
    while let Some(start) = next
        && let Some((end, kind)) = import(s, start)
    {
        let (name, length) = sort_name(s, start, end, kind, case_sensitive);
        run.push(Import {
            rank: 0,
            length,
            name,
            kind,
            start,
            end,
        });
        next = s.next_non_whitespace(end);
    }
    run
}

/// The name in lower case, with separators that come before any letter, and
/// its length for the "length" algorithm.
fn sort_name(
    s: &Stream,
    start: usize,
    end: usize,
    kind: ImportKind,
    case_sensitive: bool,
) -> (Vec<u8>, usize) {
    let mut first = s.next_non_whitespace(start).unwrap_or(end);
    if kind != ImportKind::Class {
        first = s.next_non_whitespace(first).unwrap_or(end);
    }
    let tokens = s.tokens()[first..end].iter();
    let name: Vec<u8> = tokens
        .filter(|t| !t.is_comment())
        .flat_map(|t| t.value.iter().copied())
        .collect();
    let mut length = name.trim_ascii().len();
    if kind != ImportKind::Class {
        length += if kind == ImportKind::Function { 9 } else { 6 };
    }
    let name = String::from_utf8_lossy(name.trim_ascii());
    let name = if case_sensitive {
        name.into_owned()
    } else {
        name.to_lowercase()
    };
    let separators = |c: char| {
        if c == '\\' || c.is_ascii_whitespace() {
            '\0'
        } else {
            c
        }
    };
    let name = name
        .chars()
        .map(separators)
        .collect::<String>()
        .into_bytes();
    (name, length)
}

/// Comments and whitespace between the imports stay where they are.
fn sort(s: &mut Stream, run: &[Import]) -> bool {
    let mut sorted: Vec<&Import> = run.iter().collect();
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
