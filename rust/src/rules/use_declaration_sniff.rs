use std::path::Path;

use crate::calls::relex;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs::line_end;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{CodingError, Report, is_unnamed_class};
use crate::statements::with_joined_space;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Imports one name per statement, and leaves one blank line after the last import.
pub struct UseDeclarationSniff;

impl Fixer for UseDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Namespaces\UseDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR2/Sniffs/Namespaces/UseDeclarationSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let eol = line_end(s);
            let mut changed = false;
            for i in (0..s.len()).rev() {
                if is_import(s, i)
                    && let Some((end, code)) = split(s, i, eol)
                {
                    s.replace_range(i, end, vec![Token::new(Kind::Unknown, code)]);
                    changed = true;
                }
            }
            if changed {
                relex(s);
            }
            let last = (0..s.len()).rev().find(|&i| is_import(s, i));
            if let Some(last) = last
                && let Some((i, space)) = space_after(s, last, eol)
            {
                let space = Token::new(Kind::Whitespace, space);
                if s.kind(i) == Kind::Whitespace {
                    s.remove_at(i);
                }
                s.insert_at(i, space);
                changed = true;
            }
            changed
        })
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        let namespace = f.next(0, |i| f.is_keyword(i, b"namespace"));
        for i in (0..f.len()).filter(|&i| imports(f, i)) {
            let stop = f.next(i + 1, |j| {
                f.is_any(j, &[b",", b";", b"{"]) || f.kind(j) == Kind::CloseTag
            });
            let is_group = |open: usize| {
                let before = f.prev_effective(open);
                f.is(open, b"{") && before.is_some_and(|p| f.orig(p).ends_with(b"\\"))
            };
            if stop.is_some_and(|open| is_group(open) && f.closer(open).is_none()) {
                let message = "There must be one USE keyword per declaration";
                report.add(i, "MultipleDeclarations", message);
            }
            if namespace.is_some_and(|namespace| namespace > i) {
                let message = "USE declarations must go after the namespace declaration";
                report.add(i, "UseBeforeNamespace", message);
            }
        }
        report.into_errors()
    }
}

/// The "use" at i is not one of a closure, class, trait or enum.
fn imports(f: &PhpcsFile, i: usize) -> bool {
    let scopes = f.scopes();
    let is_class = |&c: &usize| {
        matches!(scopes.codes[c], "trait" | "enum")
            || scopes.codes[c] == "class" && !is_unnamed_class(f, c)
    };
    f.is_use(i)
        && !f.is(f.next_effective(i + 1), b"(")
        && !scopes.conditions(i).iter().any(is_class)
}

fn is_import(s: &Stream, i: usize) -> bool {
    s.is_keyword(Some(i), b"use")
        && !s.is_member_name(i)
        && !s.is_punct(s.next_meaningful(i), b"(")
        && !s.in_class_like_body(i)
}

fn text(tokens: &[Token]) -> Vec<u8> {
    tokens
        .iter()
        .flat_map(|t| t.value.iter().copied())
        .collect()
}

/// The end of the import at i, and what to write for all of it.
fn split(s: &Stream, i: usize, eol: &[u8]) -> Option<(usize, Vec<u8>)> {
    let stop = s.next_punct(i, &[b";", b"{"])?;
    let end = match s.is_punct(Some(stop), b"{") {
        true => s.next_meaningful(s.match_forward(stop)?)?,
        false => stop,
    };
    if !s.is_punct(Some(end), b";") || s.has_comment(i, end) {
        return None;
    }
    let tokens = &s.tokens()[i + 1..stop];
    let keyword = [s.at(i).value.as_slice(), b" "].concat();
    let code = if s.is_punct(Some(stop), b"{") {
        let prefix = [&keyword[..], text(tokens).trim_ascii()].concat();
        split_group(&s.tokens()[stop + 1..s.match_forward(stop)?], &prefix, eol)
    } else {
        [keyword, split_list(tokens, eol)].concat()
    };
    (code != text(&s.tokens()[i..=end])).then_some((end, code))
}

fn split_list(tokens: &[Token], eol: &[u8]) -> Vec<u8> {
    let mut names = tokens.split(|t| t.is(Kind::Punct, b","));
    let first = text(names.next().unwrap_or_default());
    let first = first.trim_ascii_start();
    let modifier = tokens
        .iter()
        .find(|t| !t.is_trivia())
        .filter(|t| t.kind == Kind::Keyword)
        .map(|t| t.value.as_slice());
    let mut code = first.to_vec();
    for name in names {
        code.extend([b";", eol, b"use "].concat());
        let name = text(name);
        match modifier {
            Some(modifier) => {
                code.extend_from_slice(modifier);
                if !name.first().is_some_and(u8::is_ascii_whitespace) {
                    code.push(b' ');
                }
                code.extend_from_slice(&name);
            }
            None => code.extend_from_slice(name.trim_ascii_start()),
        }
    }
    code.push(b';');
    code
}

fn split_group(tokens: &[Token], prefix: &[u8], eol: &[u8]) -> Vec<u8> {
    let names: Vec<Vec<u8>> = tokens
        .split(|t| t.is(Kind::Punct, b","))
        .map(text)
        .filter(|name| !name.trim_ascii().is_empty())
        .collect();
    let mut code = Vec::new();
    for (n, name) in names.iter().enumerate() {
        if n > 0 {
            // blank lines stay
            let space = name.len() - name.trim_ascii_start().len();
            let breaks = name[..space].iter().filter(|&&c| c == b'\n').count();
            code.extend(eol.repeat(breaks.max(1)));
        }
        let mut item = name.trim_ascii_start();
        if n + 1 == names.len() {
            item = item.trim_ascii_end();
        }
        let modifier = [&b"function"[..], b"const"].into_iter().find(|word| {
            item.len() > word.len()
                && item[..word.len()].eq_ignore_ascii_case(word)
                && item[word.len()].is_ascii_whitespace()
        });
        match modifier {
            Some(modifier) => {
                let (modifier, rest) = item.split_at(modifier.len());
                let space = rest.len() - rest.trim_ascii_start().len();
                code.extend(
                    [
                        b"use ",
                        modifier,
                        &rest[..space],
                        &prefix[4..],
                        &rest[space..],
                    ]
                    .concat(),
                );
            }
            None => code.extend([prefix, item].concat()),
        }
        code.push(b';');
    }
    code
}

/// Where the space after the line of the import at i is, and its new value.
fn space_after(s: &Stream, i: usize, eol: &[u8]) -> Option<(usize, Vec<u8>)> {
    let stop = s.next_punct(i, &[b";", b"{"])?;
    let mut end = match s.is_punct(Some(stop), b"{") {
        true => s.next_meaningful(s.match_forward(stop)?)?,
        false => stop,
    };
    // a comment on the same line belongs to it
    while let Some(next) = s.next_non_whitespace(end)
        && s.at(next).is_comment()
        && !s.at(next).has_newline()
        && !s.tokens()[end + 1..next].iter().any(Token::has_newline)
    {
        end = next;
    }
    let next = s.next_non_whitespace(end)?;
    if s.kind(next) == Kind::CloseTag {
        return None;
    }
    let space = text(&s.tokens()[end + 1..next]);
    let breaks = space.iter().filter(|&&c| c == b'\n').count();
    if breaks == 2 {
        return None;
    }
    let fixed = match space.iter().position(|&c| c == b'\n') {
        None => [&space, eol, eol].concat(),
        Some(first) => {
            let last = space.iter().rposition(|&c| c == b'\n')?;
            [&space[..=first], eol, &space[last + 1..]].concat()
        }
    };
    Some((end + 1, fixed))
}
