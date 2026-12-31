use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_report::{CodingError, Report};
use crate::phpcs_scope::opens_scope;
use crate::rules::is_binary_operator;
use crate::stream::Stream;
use crate::token::Kind;
use std::collections::HashSet;

/// Puts arithmetic operations in parentheses: "$a = ($b + 1);".
pub struct OperatorBracketSniff;

impl Fixer for OperatorBracketSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Formatting\OperatorBracketSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Formatting/OperatorBracketSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            let others = other_ampersands(f);
            let operation = Operation { f, others };
            for i in 0..f.len() {
                if operation.is_operator(i) && operation.needs_parens(i) {
                    operation.add_parens(f, i);
                }
            }
        })
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        let others = other_ampersands(f);
        let operation = Operation { f, others };
        for i in (0..f.len()).filter(|&i| operation.is_operator(i)) {
            let is_return = f.is_keyword(f.prev_effective(i), b"return");
            if operation.is_sign(i) {
                if !is_return && f.is_space(i + 1) {
                    let message = "No space allowed between minus sign and number";
                    report.add(i, "SpacingAfterMinus", message);
                }
            } else if operation.needs_parens(i)
                && let Some((start, end)) = operation.bounds(i)
                && (start == end || start == i || end == i || !operation.is_whole(start, end))
            {
                report.add(i, "MissingBrackets", "Operation must be bracketed");
            }
        }
        report.into_errors()
    }
}

const OPERATORS: &[&[u8]] = &[
    b"+", b"-", b"*", b"/", b"%", b"**", b"<=>", b"??", b"&", b"|", b"^", b"<<", b">>",
];

struct Operation<'a> {
    f: &'a PhpcsFile,
    /// The "&" and "|" that are no operators.
    others: HashSet<usize>,
}

/// The "&" of references, and the "&" and "|" of types.
fn other_ampersands(f: &PhpcsFile) -> HashSet<usize> {
    let found: Vec<usize> = (0..f.len())
        .filter(|&i| f.is_any(i, &[b"&", b"|"]))
        .collect();
    if found.is_empty() {
        return HashSet::new();
    }
    let s = Stream::from_source(&f.src);
    let mut operators = HashSet::new();
    let mut at = 0;
    for i in 0..s.len() {
        if s.is_any_punct(Some(i), &[b"&", b"|"]) && is_binary_operator(&s, i) {
            operators.insert(at);
        }
        at += s.at(i).value.len();
    }
    found
        .into_iter()
        .filter(|&i| !operators.contains(&f.start(i)))
        .collect()
}

impl Operation<'_> {
    fn is_operator(&self, i: usize) -> bool {
        self.f.is_any(i, OPERATORS) && !self.others.contains(&i)
    }

    /// The minus at i is the sign of a number.
    fn is_sign(&self, i: usize) -> bool {
        let f = self.f;
        if !f.is(i, b"-") {
            return false;
        }
        if f.is_keyword(f.prev_effective(i), b"return") {
            return true;
        }
        let number = f.next_non_space(i + 1);
        let prev = f.prev_non_space(i);
        number.is_some_and(|number| f.kind(number) == Kind::Number)
            && prev.is_some_and(|prev| {
                let arrow = f.scopes().codes[prev];
                self.is_operator(prev)
                    || (f.is(prev, b"=>") && arrow == "=>")
                    || f.is_any(
                        prev,
                        &[
                            b"=", b"&=", b"|=", b".=", b"/=", b"-=", b"**=", b"%=", b"*=", b"+=",
                            b"^=", b"<<=", b">>=", b"??=", b"==", b"!=", b"<>", b"===", b"!==",
                            b"<=", b">=", b"<", b">",
                        ],
                    )
            })
    }

    /// The token at i is a name, also in "->static".
    fn is_name(&self, i: usize) -> bool {
        let f = self.f;
        if f.is_argument_name(i) {
            return false;
        }
        match f.kind(i) {
            Kind::Ident => {
                f.scopes().codes[i] == "string" && !self.is_constant(i) && !is_class_name(f, i)
            }
            Kind::Keyword => f.is_member_access(f.prev_effective(i)),
            _ => false,
        }
    }

    /// "true", "false" or "null".
    fn is_constant(&self, i: usize) -> bool {
        let f = self.f;
        let is_word = [&b"true"[..], b"false", b"null"]
            .iter()
            .any(|v| f.orig(i).eq_ignore_ascii_case(v));
        is_word && !f.is_member_access(f.prev_effective(i))
    }

    fn needs_parens(&self, i: usize) -> bool {
        let f = self.f;
        if self.is_sign(i) {
            return false;
        }
        let scopes = f.scopes();
        if let Some(prev) = f.prev_non_space(i) {
            let code = scopes.codes[prev];
            if f.is_any(prev, &[b",", b"(", b"{"])
                || (f.is(prev, b"["))
                || matches!(code, ":" | "case" | "exit" | "match_arrow")
            {
                return false;
            }
        }
        let paren = scopes.paren(i);
        let is_catch = |open: usize| {
            let owner = scopes.paren_owner(open);
            owner.is_some_and(|owner| f.is_keyword(owner, b"catch"))
        };
        if f.is(i, b"|") && paren.is_some_and(is_catch) {
            return false;
        }
        // is the operation alone in its parentheses?
        let Some((open, close)) = paren.and_then(|open| Some((open, f.closer(open)?))) else {
            return true;
        };
        let callee = f.prev_non_space(open);
        if let Some(callee) = callee {
            let takes_value = f.is_any_keyword(callee, &[b"switch", b"match"]);
            if f.is_keyword(callee, b"isset")
                || (opens_scope(scopes.codes[callee]) && !takes_value)
                || ((takes_value || self.is_name(callee)) && !self.fills(open, i, close))
            {
                return true;
            }
        }
        // in an index of its own
        let is_square = |&j: &usize| f.is_any(j, &[b"[", b"]"]) && !is_short_array(f, j);
        let before = (open..i).rev().find(is_square);
        let after = (i + 1..f.len()).find(is_square);
        f.is(before, b"[") && f.is(after, b"]")
    }

    /// Nothing but the operation is in the parentheses.
    fn fills(&self, open: usize, i: usize, close: usize) -> bool {
        let f = self.f;
        let is_part = |j: usize| {
            self.is_name(j)
                || self.is_operator(j)
                || matches!(f.kind(j), Kind::Variable | Kind::Number | Kind::Whitespace)
                || f.is_keyword(j, b"static")
                || is_class_name(f, j)
                || f.is_member_access(j)
                || f.is(j, b"~")
                || (f.is_any(j, &[b"[", b"]"]) && !is_short_array(f, j))
        };
        let mut before = i;
        while before > open + 1 {
            before -= 1;
            if f.is(before, b")") {
                before = f.partner(before).unwrap_or(before);
            } else if !is_part(before) {
                return false;
            }
        }
        let mut after = i + 1;
        while after < close {
            if f.is(after, b"(") {
                after = f.closer(after).unwrap_or(after);
            } else if !is_part(after) {
                return false;
            }
            after += 1;
        }
        true
    }

    /// The token at i can be a part of the operation.
    fn is_part(&self, i: usize) -> bool {
        let f = self.f;
        f.is_empty(i)
            || self.is_operator(i)
            || is_cast(f, i)
            || self.is_name(i)
            || matches!(f.kind(i), Kind::Number)
            || (f.kind(i) == Kind::Variable && f.orig(i) != b"$")
            || (f.kind(i) == Kind::String && !f.toks[i].heredoc)
            || f.is_member_access(i)
            || f.is_any_keyword(i, &[b"static", b"isset", b"array"])
            || f.orig(i).eq_ignore_ascii_case(b"self")
            || f.is(i, b"~")
    }

    /// The first and the last token of the operation.
    fn bounds(&self, i: usize) -> Option<(usize, usize)> {
        let f = self.f;
        let mut before = i;
        while before > 1 {
            before -= 1;
            if f.is_any(before, &[b")", b"]"]) && f.partner(before).is_some() {
                before = f.partner(before).unwrap_or(before);
            } else if !self.is_part(before) {
                before += 1;
                break;
            }
        }
        let start = f.next_effective(before)?;
        if is_void_cast(f, start) {
            return None;
        }
        let mut after = i + 1;
        while after < f.len() {
            if f.is_any(after, &[b"(", b"["]) {
                after = f.closer(after)?;
            } else if !self.is_part(after) && !f.is(after, b"=") && !f.is_keyword(after, b"new") {
                break;
            }
            after += 1;
        }
        Some((start, f.prev_effective(after).unwrap_or(i)))
    }

    fn add_parens(&self, f: &PhpcsFixer, i: usize) {
        let Some((start, end)) = self.bounds(i) else {
            return;
        };
        if start == end || start == i || end == i || !self.is_whole(start, end) {
            return;
        }
        f.changeset(|| {
            f.prepend(start, b"(");
            f.append(end, b")");
        });
    }

    /// Parentheses around the tokens keep what the code does.
    fn is_whole(&self, start: usize, end: usize) -> bool {
        let f = self.f;
        if self.is_operator(end) || is_cast(f, end) {
            return false;
        }
        let mut lowest = u8::MAX;
        let mut j = start;
        while j <= end {
            if !self.others.contains(&j) {
                lowest = lowest.min(precedence(f, j).unwrap_or(u8::MAX));
            }
            j = f.closer(j).unwrap_or(j) + 1;
        }
        let before = f.prev_effective(start);
        let after = f.next_effective(end + 1);
        // a word that the value goes on with
        let goes_on = after.is_some_and(|j| {
            matches!(f.kind(j), Kind::Ident | Kind::Variable | Kind::String)
                || f.is_any_keyword(j, &[b"function", b"fn", b"new"])
                || f.is_any(j, &[b"{", b"("])
        });
        let binds_before = before.is_some_and(|j| {
            let found = precedence(f, j).filter(|&found| found > 0);
            is_prefix(f, j) || found.is_some_and(|found| found >= lowest)
        });
        let binds_after = after.and_then(|j| precedence(f, j));
        !goes_on && !binds_before && binds_after.is_none_or(|found| found <= lowest)
    }
}

/// The token belongs to the value behind it, like the "!" of "!$a ?? $b".
fn is_prefix(f: &PhpcsFile, i: usize) -> bool {
    f.is_any(i, &[b"!", b"@", b"++", b"--", b"$", b"\\"])
        || f.is_any_keyword(i, &[b"new", b"clone"])
}

/// How strong the operator at i binds.
fn precedence(f: &PhpcsFile, i: usize) -> Option<u8> {
    if f.is_keyword(i, b"instanceof") {
        return Some(13);
    }
    if f.kind(i) != Kind::Punct {
        return None;
    }
    Some(match f.orig(i) {
        b"++" | b"--" => 15,
        b"**" => 14,
        b"*" | b"/" | b"%" => 12,
        b"+" | b"-" => 11,
        b"<<" | b">>" => 10,
        b"." => 9,
        b"<" | b"<=" | b">" | b">=" => 8,
        b"==" | b"!=" | b"===" | b"!==" | b"<>" | b"<=>" => 7,
        b"&" => 6,
        b"^" => 5,
        b"|" => 4,
        b"&&" => 3,
        b"||" => 2,
        b"??" => 1,
        b"=" => 0,
        _ => return None,
    })
}

fn is_short_array(f: &PhpcsFile, i: usize) -> bool {
    let open = if f.is(i, b"]") { f.partner(i) } else { Some(i) };
    open.is_some_and(|open| f.is_short_array(open))
}

/// "self" or "parent".
fn is_class_name(f: &PhpcsFile, i: usize) -> bool {
    let is_word = [&b"self"[..], b"parent"]
        .iter()
        .any(|v| f.orig(i).eq_ignore_ascii_case(v));
    is_word && !f.is_member_access(f.prev_effective(i))
}

fn is_cast(f: &PhpcsFile, i: usize) -> bool {
    f.kind(i) == Kind::Punct && f.orig(i).len() > 2 && f.orig(i)[0] == b'('
}

/// PHP 8.5's "(void)".
fn is_void_cast(f: &PhpcsFile, i: usize) -> bool {
    let word = f.next_non_space(i + 1);
    f.is(i, b"(")
        && word.is_some_and(|word| f.orig(word).eq_ignore_ascii_case(b"void"))
        && f.is(word.and_then(|word| f.next_non_space(word + 1)), b")")
}
