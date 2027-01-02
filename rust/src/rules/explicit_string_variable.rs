use super::multiline_string_to_heredoc::chunks;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Part, Token, split_binary_prefix};

/// Wraps the variables in strings in braces: "$a $b[key]" -> "{$a} {$b['key']}".
/// Leaves backtick literals alone.
pub struct ExplicitStringVariable;

impl Fixer for ExplicitStringVariable {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\StringNotation\ExplicitStringVariableFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}StringNotation/ExplicitStringVariableFixer.php")
    }

    fn priority(&self) -> i32 {
        16
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut backticks = 0;
        for i in (0..s.len()).rev() {
            let t = s.at(i);
            let is_backtick = t.is_shell_exec() && t.part != Part::Whole;
            if t.kind == Kind::String
                && t.part == Part::Head
                && backticks % 2 == 0
                && let Some(chunks) = chunks(s, i)
            {
                changed |= wrap_variables(s, &chunks);
            }
            backticks += i32::from(is_backtick);
        }
        changed
    }
}

fn wrap_variables(s: &mut Stream, chunks: &[usize]) -> bool {
    let mut groups: Vec<(usize, usize)> = Vec::new();
    let mut is_collecting = false;
    let mut after_expression = false;
    // PHP-CS-Fixer counts the brackets of a whole run of variables
    let mut brackets = 0;
    for (k, pair) in chunks.windows(2).enumerate() {
        let v = s.at(pair[0]).value.as_slice();
        let edges = scan_chunk(v, k == 0, after_expression);
        after_expression = edges.opens_expression;
        if edges.has_text {
            is_collecting = edges.ends_with_text;
            brackets = 0;
        } else if v.windows(2).any(|w| w == b"${") {
            is_collecting = false;
        }
        if after_expression || !is_collecting {
            continue;
        }
        for i in pair[0] + 1..pair[1] {
            if s.kind(i) == Kind::Variable && brackets != 1 {
                groups.push((i, i));
            } else if let Some(group) = groups.last_mut() {
                group.1 = i;
                brackets += usize::from(s.is_any_punct(Some(i), &[b"[", b"]"]));
            }
        }
    }
    for &(first, last) in groups.iter().rev() {
        for i in first + 1..last {
            if s.is_punct(Some(i + 1), b"]") && is_text_key(s, i) {
                let is_negative = s.is_punct(Some(i - 1), b"-");
                let sign: &[u8] = if is_negative { b"-" } else { b"" };
                let key = [b"'", sign, s.at(i).value.as_slice(), b"'"].concat();
                let start = i - usize::from(is_negative);
                s.set(i, Token::new(Kind::String, key));
                if is_negative {
                    s.clear(start);
                }
            }
        }
        close_group(s, last + 1);
        open_group(s, first);
    }
    !groups.is_empty()
}

/// The key at i is a name, or a number that is no integer key, like "07".
fn is_text_key(s: &Stream, i: usize) -> bool {
    let v = s.at(i).value.as_slice();
    if s.kind(i) != Kind::Number {
        return s.kind(i) == Kind::Ident;
    }
    let is_negative = s.is_punct(Some(i - 1), b"-");
    let is_integer = v.iter().all(u8::is_ascii_digit)
        && (v[0] != b'0' || (v.len() == 1 && !is_negative))
        && str::from_utf8(v).is_ok_and(|v| v.parse::<i64>().is_ok());
    !is_integer
}

fn close_group(s: &mut Stream, i: usize) {
    if s.kind(i) == Kind::String && s.at(i).part != Part::Whole {
        let v = [b"}", s.at(i).value.as_slice()].concat();
        s.set_value(i, v);
    } else {
        insert_text(s, i, b"}");
    }
}

fn open_group(s: &mut Stream, i: usize) {
    if s.kind(i - 1) != Kind::String || s.at(i - 1).part == Part::Whole {
        insert_text(s, i, b"{");
        return;
    }
    let mut v = s.at(i - 1).value.to_vec();
    // "$$a" would become the variable variable "${$a}"
    if let Some(before) = v.strip_suffix(b"$") {
        let slashes = before.iter().rev().take_while(|&&c| c == b'\\').count();
        if slashes % 2 == 0 {
            v.insert(v.len() - 1, b'\\');
        }
    }
    v.push(b'{');
    s.set_value(i - 1, v);
}

fn insert_text(s: &mut Stream, i: usize, v: &[u8]) {
    let mut t = Token::new(Kind::String, v);
    t.part = Part::Mid;
    s.insert_at(i, t);
}

struct Edges {
    /// It has text or a quote, not only the braces of expressions.
    has_text: bool,
    ends_with_text: bool,
    /// It ends with "{", "${" or "${name", so an expression follows.
    opens_expression: bool,
}

fn scan_chunk(v: &[u8], is_head: bool, after_expression: bool) -> Edges {
    let mut edges = Edges {
        has_text: is_head,
        ends_with_text: is_head,
        opens_expression: false,
    };
    let mut p = 0;
    if is_head {
        let (prefix, rest) = split_binary_prefix(v);
        p = prefix.len() + 1;
        if rest.starts_with(b"<<<") {
            p = v
                .iter()
                .position(|&c| c == b'\n')
                .map_or(v.len(), |n| n + 1);
        }
    } else if after_expression {
        p = 1; // the "}" that closes the expression
    }
    while p < v.len() {
        if v[p..].starts_with(b"${") {
            let name = v[p + 2..]
                .iter()
                .take_while(|&&c| c == b'_' || c >= 0x80 || c.is_ascii_alphanumeric());
            let end = p + 2 + name.count();
            edges.ends_with_text = false;
            if v.get(end) == Some(&b'}') {
                p = end + 1;
                continue;
            }
            edges.opens_expression = true;
            return edges;
        }
        if v[p] == b'{' && p == v.len() - 1 {
            edges.ends_with_text = false;
            edges.opens_expression = true;
            return edges;
        }
        p += if v[p] == b'\\' { 2 } else { 1 };
        edges.has_text = true;
        edges.ends_with_text = true;
    }
    edges
}
