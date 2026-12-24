use std::collections::BTreeMap;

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
        // index -> last index to drop, and what to write there
        let mut edits: BTreeMap<usize, (usize, Vec<Token>)> = BTreeMap::new();
        for scope in &symbols.scopes {
            let imports: Vec<Import> = (scope.start..=scope.end)
                .filter(|&i| symbols.is_import(i))
                .filter_map(|i| import_at(s, i))
                .collect();
            for (kind, group_type) in [
                (&b""[..], "classy"),
                (b"function", "functions"),
                (b"const", "constants"),
            ] {
                let is_grouped = |types: &Vec<String>| types.iter().any(|t| t == group_type);
                if self.group_types.as_ref().is_none_or(is_grouped) {
                    group(&imports, kind, &mut edits);
                }
            }
        }
        let changed = !edits.is_empty();
        for (start, (end, tokens)) in edits.into_iter().rev() {
            s.replace_range(start, end, tokens);
        }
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

/// Writes the groups of one kind in place of its first grouped import.
fn group(imports: &[Import], kind: &[u8], edits: &mut BTreeMap<usize, (usize, Vec<Token>)>) {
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
    let mut tokens = Vec::new();
    for group in grouped.chunk_by(|a, b| a.namespace == b.namespace) {
        tokens.extend(group_tokens(group));
    }
    for (at, import) in grouped.iter().enumerate() {
        let tokens = if at == 0 {
            std::mem::take(&mut tokens)
        } else {
            Vec::new()
        };
        edits.insert(import.start, (import.end, tokens));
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
