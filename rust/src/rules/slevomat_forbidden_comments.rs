use regex::bytes::Regex;

use super::slevomat_forbidden_annotations::{php_trim, string_list};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::spaces_to_tabs;
use crate::phpcs_file::DocPart;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::slevomat_phpdoc::{doc_closer, is_doc_open};
use crate::stream::Stream;

/// Removes the parts of doc comment descriptions the configured patterns
/// match; none by default.
#[derive(Clone, Default)]
pub struct ForbiddenComments {
    patterns: Vec<Regex>,
    invalid: bool,
}

impl Fixer for ForbiddenComments {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Commenting\ForbiddenCommentsSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Commenting/ForbiddenCommentsSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut configured = self.clone();
        if let Some(list) = string_list(options.get("forbiddenCommentPatterns")) {
            configured.patterns.clear();
            configured.invalid = false;
            for p in list {
                match compile_pattern(&p) {
                    Some(re) => configured.patterns.push(re),
                    // upstream throws on an invalid pattern, so ECS fixes nothing
                    None => configured.invalid = true,
                }
            }
        }
        Some(Box::new(configured))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if self.invalid || self.patterns.is_empty() {
            return false;
        }
        fix_file(s, |f| {
            for open in 0..f.len() {
                if is_doc_open(f, open) {
                    self.process(f, open);
                }
            }
        })
    }
}

/// A PCRE pattern with delimiters and flags as Go's regexp of blink, None
/// where blink cannot compile it.
pub(super) fn compile_pattern(p: &str) -> Option<Regex> {
    let b = p.as_bytes();
    if b.len() < 2 {
        return None;
    }
    let close = match b[0] {
        b'(' => b')',
        b'[' => b']',
        b'{' => b'}',
        b'<' => b'>',
        c => c,
    };
    let end = b.iter().rposition(|&c| c == close).filter(|&e| e > 0)?;
    let (body, flags) = (&p[1..end], &p[end + 1..]);
    let mut prefix = String::new();
    for c in flags.chars() {
        match c {
            'i' | 'm' | 's' => prefix.push(c),
            'u' | 'D' => {}
            _ => return None,
        }
    }
    let body = go_syntax(body)?;
    let body = if prefix.is_empty() {
        body
    } else {
        format!("(?{prefix}){body}")
    };
    Regex::new(&body).ok()
}

/// Rewrites Go regexp syntax where the regex crate reads it otherwise: Perl
/// classes and word boundaries are ASCII in Go, and "[", "&", "~" and "--"
/// are plain in a Go character class. None for what Go does not compile.
fn go_syntax(body: &str) -> Option<String> {
    let mut out = String::with_capacity(body.len());
    let mut chars = body.chars().peekable();
    let mut in_class = false;
    // the class just opened, where "]" and "^" are still literal
    let mut class_start = false;
    while let Some(c) = chars.next() {
        let at_start = std::mem::take(&mut class_start);
        if c == '\\' {
            let e = chars.next()?;
            let ascii = match (e, in_class) {
                ('d', false) => Some("[0-9]"),
                ('D', false) => Some("[^0-9]"),
                ('w', false) => Some("[0-9A-Za-z_]"),
                ('W', false) => Some("[^0-9A-Za-z_]"),
                ('s', false) => Some(r"[\t\n\x0C\r ]"),
                ('S', false) => Some(r"[^\t\n\x0C\r ]"),
                ('b', false) => Some(r"(?-u:\b)"),
                ('B', false) => Some(r"(?-u:\B)"),
                ('d', true) => Some("0-9"),
                ('D', true) => Some("[^0-9]"),
                ('w', true) => Some("0-9A-Za-z_"),
                ('W', true) => Some("[^0-9A-Za-z_]"),
                ('s', true) => Some(r"\t\n\x0C\r "),
                ('S', true) => Some(r"[^\t\n\x0C\r ]"),
                _ => None,
            };
            match ascii {
                Some(v) => out.push_str(v),
                None => {
                    out.push('\\');
                    out.push(e);
                }
            }
            continue;
        }
        if !in_class {
            out.push(c);
            if c == '[' {
                in_class = true;
                class_start = true;
                if chars.peek() == Some(&'^') {
                    out.push(chars.next()?);
                }
            }
            continue;
        }
        match c {
            ']' if !at_start => {
                in_class = false;
                out.push(c);
            }
            '[' if chars.peek() == Some(&':') => {
                // a POSIX class like [:alpha:]
                out.push(c);
                for p in chars.by_ref() {
                    out.push(p);
                    if p == ']' {
                        break;
                    }
                }
            }
            '[' | '&' | '~' => {
                out.push('\\');
                out.push(c);
            }
            '-' if chars.peek() == Some(&'-') => out.push_str(r"\-"),
            ']' => out.push_str(r"\]"),
            _ => out.push(c),
        }
    }
    Some(out)
}

/// DocCommentHelper::getDocCommentDescription of a doc comment opener.
fn description(f: &PhpcsFixer, open: usize) -> Vec<(usize, Vec<u8>)> {
    let closer = doc_closer(f, open);
    let is_part = |i: usize, part: DocPart| f.doc(i) == Some(part);
    let Some(start) =
        (open + 1..closer).find(|&j| !is_part(j, DocPart::Space) && !is_part(j, DocPart::Star))
    else {
        return Vec::new();
    };
    if !is_part(start, DocPart::Text) {
        return Vec::new();
    }
    let after = (start + 1..closer + 1)
        .find(|&j| is_part(j, DocPart::Tag) || is_part(j, DocPart::Close))
        .unwrap_or(closer + 1);
    (start..after)
        .filter(|&j| is_part(j, DocPart::Text))
        .map(|j| (j, php_trim(f.content(j)).to_vec()))
        .collect()
}

/// preg_replace of "~[set]+$~": "$" also matches before a final newline.
fn trim_trailing(v: &[u8], set: &[u8]) -> Option<Vec<u8>> {
    let (body, nl): (&[u8], &[u8]) = match v.strip_suffix(b"\n") {
        Some(body) if !set.contains(&b'\n') => (body, b"\n"),
        _ => (v, b""),
    };
    let end = body
        .iter()
        .rposition(|c| !set.contains(c))
        .map_or(0, |i| i + 1);
    (end != body.len()).then(|| [&body[..end], nl].concat())
}

/// `^[\t\n\v\f\r *]*$` of Go's regexp.
fn is_empty_block(v: &[u8]) -> bool {
    v.iter()
        .all(|c| matches!(c, b'\t' | b'\n' | b'\x0b' | b'\x0c' | b'\r' | b' ' | b'*'))
}

impl ForbiddenComments {
    fn process(&self, f: &PhpcsFixer, open: usize) {
        let comments = description(f, open);
        if comments.is_empty() {
            return;
        }
        let closer = doc_closer(f, open);
        for re in &self.patterns {
            for (pointer, content) in &comments {
                if !re.is_match(content) {
                    continue;
                }
                f.changeset(|| {
                    f.replace(*pointer, spaces_to_tabs(&re.replace_all(content, &b""[..])));
                    for j in (open + 1..*pointer).rev() {
                        let Some(v) = trim_trailing(f.content(j), b" ") else {
                            break;
                        };
                        f.replace(j, spaces_to_tabs(&v));
                    }
                    let block: Vec<u8> = (open + 1..closer).flat_map(|j| f.text(j)).collect();
                    if is_empty_block(&block) {
                        if open > 0
                            && let Some(v) = trim_trailing(f.content(open - 1), b" \t")
                        {
                            f.replace(open - 1, spaces_to_tabs(&v));
                        }
                        (open..=closer).for_each(|j| f.clear(j));
                        let after = closer + 1;
                        if after < f.len() {
                            let v = f.content(after);
                            let start = v
                                .iter()
                                .position(|c| !matches!(c, b'\r' | b'\n'))
                                .unwrap_or(v.len());
                            if start > 0 {
                                f.replace(after, spaces_to_tabs(&v[start..]));
                            }
                        }
                    }
                });
            }
        }
    }
}
