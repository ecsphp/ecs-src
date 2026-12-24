use crate::calls::relex;
use crate::doc_comments::is_doc;
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{TAB_WIDTH, char_count, column, expand_tabs, is_annotation};
use crate::phpcs_file::{DocPart, PhpcsFile};
use crate::phpcs_fixer::fix_file;
use crate::stream::Stream;
use crate::token::Kind;

/// Leaves one space of several in a row, but for indentation and where an
/// option ignores them.
#[derive(Clone, Copy, Default)]
pub struct DuplicateSpaces {
    pub ignore_before_assignment: bool,
    pub ignore_in_annotation: bool,
    pub ignore_in_comment: bool,
    pub ignore_in_parameters: bool,
    pub ignore_in_match: bool,
}

impl Fixer for DuplicateSpaces {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Whitespaces\DuplicateSpacesSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Whitespaces/DuplicateSpacesSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        for (key, field) in [
            (
                "ignoreSpacesBeforeAssignment",
                &mut rule.ignore_before_assignment,
            ),
            ("ignoreSpacesInAnnotation", &mut rule.ignore_in_annotation),
            ("ignoreSpacesInComment", &mut rule.ignore_in_comment),
            ("ignoreSpacesInParameters", &mut rule.ignore_in_parameters),
            ("ignoreSpacesInMatch", &mut rule.ignore_in_match),
        ] {
            if let Some(v) = options.get(key).and_then(Value::as_bool) {
                *field = v;
            }
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.ignores() {
            return self.fix_with_ignores(s);
        }
        let mut changed = false;
        for i in 0..s.len() {
            let fixed = match s.kind(i) {
                Kind::Whitespace => squeezed_space(s, i),
                _ if is_doc(s.at(i)) => Some(squeezed_doc(&s.at(i).value, column(s, i))),
                _ => None,
            };
            if let Some(fixed) = fixed.filter(|fixed| *fixed != s.at(i).value) {
                s.set_value(i, fixed);
                changed = true;
            }
        }
        if changed {
            relex(s);
        }
        changed
    }
}

/// The whitespace up to its first line break, with one space.
fn squeezed_space(s: &Stream, i: usize) -> Option<Vec<u8>> {
    let before = s.at(i.checked_sub(1)?);
    if before.value.ends_with(b"\n") {
        return None;
    }
    let v = &s.at(i).value;
    let column = column(s, i);
    let end = blanks(v);
    let width = expand_tabs(&v[..end], column).1 - column;
    (width > 1).then(|| [b" ", &v[end..]].concat())
}

fn squeezed_doc(doc: &[u8], mut column: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(doc.len());
    for (n, line) in doc.split_inclusive(|&c| c == b'\n').enumerate() {
        let mut start = match n {
            0 => 3,
            _ => line
                .iter()
                .take_while(|c| matches!(c, b' ' | b'\t'))
                .count(),
        };
        if n > 0 && line.get(start) == Some(&b'*') {
            start += 1;
            let blanks = blanks(&line[start..]);
            let is_text = !matches!(line.get(start + blanks), None | Some(b'@' | b'\r' | b'\n'));
            if is_text {
                start += blanks;
            }
        }
        let start = start.min(line.len());
        out.extend_from_slice(&line[..start]);
        column = expand_tabs(&line[..start], column).1;
        if is_annotation(&line[start..]) {
            out.extend_from_slice(&line[start..]);
        } else {
            squeeze(&line[start..], column, &mut out);
        }
        column = 0;
    }
    out
}

fn blanks(v: &[u8]) -> usize {
    v.iter().take_while(|c| matches!(c, b' ' | b'\t')).count()
}

fn squeeze(v: &[u8], mut column: usize, out: &mut Vec<u8>) {
    let mut rest = v;
    while !rest.is_empty() {
        let blanks = blanks(rest);
        let width = expand_tabs(&rest[..blanks], column).1 - column;
        if width > 1 {
            out.push(b' ');
        } else {
            out.extend_from_slice(&rest[..blanks]);
        }
        column += width;
        rest = &rest[blanks..];
        let is_blank = |c: &u8| matches!(c, b' ' | b'\t');
        let text = rest.iter().position(is_blank).unwrap_or(rest.len());
        out.extend_from_slice(&rest[..text]);
        column = (column + char_count(&rest[..text])) % (TAB_WIDTH * 1024);
        rest = &rest[text..];
    }
}

/// Tokens::ASSIGNMENT_TOKENS, with "=>".
const ASSIGNMENTS: &[&str] = &[
    "=", "&=", "|=", ".=", "/=", "-=", "**=", "%=", "*=", "+=", "^=", "=>", "<<=", ">>=", "??=",
];

impl DuplicateSpaces {
    fn ignores(&self) -> bool {
        self.ignore_before_assignment
            || self.ignore_in_annotation
            || self.ignore_in_comment
            || self.ignore_in_parameters
            || self.ignore_in_match
    }

    /// The sniff as Slevomat runs it, token by token.
    fn fix_with_ignores(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for i in 0..f.len() {
                let is_code = f.kind(i) == Kind::Whitespace;
                let is_doc = matches!(f.doc(i), Some(DocPart::Space | DocPart::Text));
                if !is_code && !is_doc {
                    continue;
                }
                let content = f.content(i);
                let is_command = f.doc(i) == Some(DocPart::Text) && is_annotation(content);
                if f.column(i) == 1 || content == f.eol || is_command {
                    continue;
                }
                let is_ignored = match is_code {
                    true => self.ignores_code(f, i),
                    false => self.ignores_doc(f, i),
                };
                if is_ignored {
                    continue;
                }
                let fixed = single_spaces(content);
                if fixed != content {
                    f.changeset(|| f.replace_tabs(i, &fixed));
                }
            }
        })
    }

    fn ignores_code(&self, f: &PhpcsFile, i: usize) -> bool {
        let Some(after) = f.next_non_space(i + 1) else {
            return false;
        };
        let codes = &f.scopes().codes;
        if self.ignore_before_assignment && ASSIGNMENTS.contains(&codes[after]) {
            return true;
        }
        if self.ignore_in_parameters {
            let mut variable = Some(after);
            if f.is_any(after, &[b"&", b"..."]) {
                variable = f.next_non_space(after + 1);
            }
            if let Some(variable) = variable.filter(|&v| f.is_variable(v))
                && is_parameter(f, variable)
            {
                return true;
            }
        }
        self.ignore_in_match && codes[after] == "match_arrow"
    }

    fn ignores_doc(&self, f: &PhpcsFile, i: usize) -> bool {
        if self.ignore_in_comment {
            return true;
        }
        let next = (i + 1 < f.len()).then(|| f.doc(i + 1)).flatten();
        let is_after_star = i > 0 && f.doc(i - 1) == Some(DocPart::Star);
        if is_after_star && next == Some(DocPart::Text) && !is_annotation(f.content(i + 1)) {
            return true;
        }
        if !self.ignore_in_annotation {
            return false;
        }
        let start = f.prev(i, |j| {
            matches!(f.doc(j), Some(DocPart::Open | DocPart::Tag))
        });
        start.is_some_and(|start| f.doc(start) == Some(DocPart::Tag))
            && i + 1 < f.len()
            && next != Some(DocPart::Close)
    }
}

/// ParameterHelper::isParameter: the innermost parentheses around the variable
/// are those of a function, closure or arrow function.
fn is_parameter(f: &PhpcsFile, variable: usize) -> bool {
    let scopes = f.scopes();
    let Some(open) = scopes.paren(variable) else {
        return false;
    };
    let codes = &scopes.codes;
    match scopes.paren_owner(open) {
        Some(owner) => matches!(codes[owner], "function" | "fn"),
        None => {
            let mut before = f.prev_effective(open);
            if f.is(before, b"&") {
                before = before.and_then(|b| f.prev_effective(b));
            }
            before.is_some_and(|b| {
                codes[b] == "fn" && scopes.scopes[b].opener.is_some_and(|opener| opener > open)
            })
        }
    }
}

/// Each run of spaces as one.
fn single_spaces(v: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len());
    for &c in v {
        if c != b' ' || out.last() != Some(&b' ') {
            out.push(c);
        }
    }
    out
}
