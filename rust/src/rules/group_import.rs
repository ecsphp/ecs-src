use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::symbols::Symbols;
use crate::token::{Kind, Token};

/// Groups imports of the same namespace: "use Foo\{A, B as C};".
#[derive(Clone, Default)]
pub struct GroupImport {
    /// "classy", "functions" and "constants"; None for all of them
    pub group_types: Option<Vec<String>>,
}

impl Fixer for GroupImport {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Import\GroupImportFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Import/GroupImportFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(types) = options.get("group_types") {
            let types = types.as_array().unwrap_or_default();
            let types = types.iter().filter_map(Value::as_str);
            f.group_types = Some(types.map(str::to_string).collect());
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"use")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let symbols = Symbols::new(s);
        let scopes: Vec<Vec<Import>> = symbols
            .scopes
            .iter()
            .map(|scope| {
                (scope.start..=scope.end)
                    .filter(|&i| symbols.is_import(i))
                    .filter_map(|i| import_at(s, i))
                    .collect()
            })
            .collect();
        let mut changed = false;
        for imports in scopes.iter().rev() {
            let kinds = [
                (&b""[..], "classy"),
                (b"function", "functions"),
                (b"const", "constants"),
            ];
            let groups: Vec<Vec<&Import>> = kinds
                .into_iter()
                .filter(|(_, group_type)| {
                    let is_grouped = |types: &Vec<String>| types.iter().any(|t| t == group_type);
                    self.group_types.as_ref().is_none_or(is_grouped)
                })
                .map(|(kind, _)| grouped(imports, kind))
                .filter(|group| !group.is_empty())
                .collect();
            for import in groups.iter().flatten() {
                for i in import.start..=import.end {
                    if !s.at(i).is_comment() {
                        s.clear(i);
                    }
                }
            }
            for group in &groups {
                insert_groups(s, group);
                changed = true;
            }
        }
        s.clear_empty_tokens();
        changed
    }
}

struct Import {
    start: usize,
    end: usize,
    /// "function", "const" or nothing
    kind: &'static [u8],
    /// With the "\" at its end.
    namespace: Vec<u8>,
    name: Vec<u8>,
    alias: Option<Vec<u8>>,
}

/// The import of one name from a namespace.
fn import_at(s: &Stream, start: usize) -> Option<Import> {
    let mut i = s.next_meaningful(start)?;
    let kinds: [&[u8]; 2] = [b"function", b"const"];
    let kind = kinds
        .into_iter()
        .find(|kind| s.is_keyword(Some(i), kind))
        .unwrap_or_default();
    if !kind.is_empty() {
        i = s.next_meaningful(i)?;
    }
    let mut full = Vec::new();
    let mut alias = None;
    while !s.is_punct(Some(i), b";") {
        let t = s.at(i);
        if s.is_keyword(Some(i), b"as") {
            i = s.next_meaningful(i)?;
            alias = Some(s.at(i).value.to_vec());
        } else if t.kind == Kind::Ident || s.is_punct(Some(i), b"\\") {
            full.extend_from_slice(&t.value);
        } else {
            return None;
        }
        i = s.next_meaningful(i)?;
    }
    let slash = full
        .iter()
        .rposition(|&c| c == b'\\')
        .filter(|&at| at > 0)?;
    let name = full.split_off(slash + 1);
    let has_space = i + 1 < s.len() && s.kind(i + 1) == Kind::Whitespace;
    Some(Import {
        start,
        end: i + usize::from(has_space),
        kind,
        namespace: full,
        name,
        alias,
    })
}

/// The imports of one kind that share their namespace with another one.
fn grouped<'a>(imports: &'a [Import], kind: &[u8]) -> Vec<&'a Import> {
    let of_kind: Vec<&Import> = imports
        .iter()
        .filter(|import| import.kind == kind)
        .collect();
    let mut grouped: Vec<&Import> = of_kind
        .iter()
        .copied()
        .filter(|import| {
            let same = |other: &&&Import| other.namespace == import.namespace;
            of_kind.iter().filter(same).count() > 1
        })
        .collect();
    grouped.sort_by_key(|import| (import.namespace.len(), &import.namespace, &import.name));
    grouped
}

/// Writes the groups to the first free place from where the first import was.
/// As in PHP-CS-Fixer, groups written before may have moved that place.
fn insert_groups(s: &mut Stream, imports: &[&Import]) {
    let tokens = imports
        .chunk_by(|a, b| a.namespace == b.namespace)
        .flat_map(group_tokens)
        .collect();
    let place = (imports[0].start..s.len()).find(|&i| s.at(i).value.is_empty());
    if let Some(place) = place {
        s.insert_slice_at(place, tokens);
    }
}

fn group_tokens(group: &[&Import]) -> Vec<Token> {
    let punct = |v: &[u8]| Token::new(Kind::Punct, v);
    let space = || Token::new(Kind::Whitespace, b" ");
    let first = group[0];
    let mut tokens = vec![Token::new(Kind::Keyword, b"use"), space()];
    if !first.kind.is_empty() {
        tokens.extend([Token::new(Kind::Keyword, first.kind), space()]);
    }
    let namespace = &first.namespace[..first.namespace.len() - 1];
    for (at, part) in namespace.split(|&c| c == b'\\').enumerate() {
        if at > 0 || !part.is_empty() {
            tokens.push(Token::new(Kind::Ident, part));
        }
        tokens.push(punct(b"\\"));
    }
    tokens.push(punct(b"{"));
    for (at, import) in group.iter().enumerate() {
        if at > 0 {
            tokens.extend([punct(b","), space()]);
        }
        tokens.push(Token::new(Kind::Ident, import.name.as_slice()));
        if let Some(alias) = &import.alias {
            tokens.extend([
                space(),
                Token::new(Kind::Keyword, b"as"),
                space(),
                Token::new(Kind::Ident, alias.as_slice()),
            ]);
        }
    }
    tokens.extend([
        punct(b"}"),
        punct(b";"),
        Token::new(Kind::Whitespace, b"\n"),
    ]);
    tokens
}
