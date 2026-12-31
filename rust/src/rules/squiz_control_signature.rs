use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, find, spaces, trim};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_report::{CodingError, Report};
use crate::sniff_options::size;
use crate::stream::Stream;
use crate::token::Kind;

const KEYWORDS: &[&str] = &[
    "try", "catch", "finally", "do", "while", "for", "if", "foreach", "else", "elseif", "switch",
    "match",
];

/// One space after a control keyword, after its condition and between a "}" and
/// "else", "catch", ...; the body starts on the line after the "{".
#[derive(Clone, Copy)]
pub struct SquizControlSignature {
    pub required_spaces_before_colon: usize,
}

impl Default for SquizControlSignature {
    fn default() -> Self {
        Self {
            required_spaces_before_colon: 1,
        }
    }
}

impl Fixer for SquizControlSignature {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\ControlStructures\ControlSignatureSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/ControlStructures/ControlSignatureSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            required_spaces_before_colon: size(
                options,
                "requiredSpacesBeforeColon",
                self.required_spaces_before_colon,
            ),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_tokens(
            s,
            |f, i| KEYWORDS.contains(&f.scopes().codes[i]),
            |f, i| self.process(f, i),
        )
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for i in (0..f.len()).filter(|&i| KEYWORDS.contains(&f.scopes().codes[i])) {
            let closer = closer_before(f, i).filter(|&closer| has_comment(f, closer, i));
            let Some(closer) = closer.filter(|_| f.next_effective(i + 1).is_some()) else {
                continue;
            };
            let found = match spaces_behind(f, closer, i) {
                Some(1) => continue,
                Some(found) => found.to_string(),
                None => "newline".to_string(),
            };
            let message = format!("Expected 1 space after closing brace; {found} found");
            report.add(closer, "SpaceAfterCloseBrace", message);
        }
        report.into_errors()
    }
}

/// The spaces of the whitespace at i as the sniff counts them: none when it is
/// no whitespace, and no number when it holds a line break.
fn found_spaces(f: &PhpcsFile, i: usize) -> Option<usize> {
    if !f.is_space(i) {
        return Some(0);
    }
    find(f.content(i), f.eol).is_none().then(|| f.length(i))
}

/// The "}" that the keyword at i goes on after.
fn closer_before(f: &PhpcsFile, i: usize) -> Option<usize> {
    let scopes = f.scopes();
    let code = |j: usize| scopes.codes[j];
    let is_alternative = scopes.scopes[i]
        .opener
        .is_some_and(|open| code(open) == ":");
    let closer = f.prev_effective(i).filter(|&c| code(c) == "}");
    match code(i) {
        "while" if scopes.scopes[i].closer.is_none() => {
            closer.filter(|&c| scopes.scopes[c].condition.is_some_and(|d| code(d) == "do"))
        }
        "else" | "elseif" | "catch" | "finally" if !is_alternative => closer,
        _ => None,
    }
}

/// The spaces between a "}" and the keyword at i, or None for a line break.
fn spaces_behind(f: &PhpcsFile, closer: usize, i: usize) -> Option<usize> {
    if !f.is_space(closer + 1) {
        Some(0)
    } else if f.line(closer) != f.line(i) {
        None
    } else if f.content(closer + 1) != b" " {
        Some(f.length(closer + 1))
    } else {
        Some(1)
    }
}

fn has_comment(f: &PhpcsFile, closer: usize, i: usize) -> bool {
    (closer + 1..i).any(|j| matches!(f.kind(j), Kind::Comment | Kind::DocComment))
}

impl SquizControlSignature {
    fn process(&self, f: &PhpcsFixer, i: usize) {
        if f.next_effective(i + 1).is_none() {
            return;
        }
        let scopes = f.scopes();
        let code = |j: usize| scopes.codes[j];
        let opener = scopes.scopes[i].opener;
        let is_alternative = opener.is_some_and(|open| code(open) == ":");
        let paren_closer = scopes.paren_closer(i);

        let expected = match paren_closer.is_none() && is_alternative {
            true => self.required_spaces_before_colon,
            false => 1,
        };
        let found = match f.is_space(i + 1) && f.content(i + 1) == b" " {
            true => Some(1),
            false => found_spaces(f, i + 1),
        };
        if found != Some(expected) {
            if found == Some(0) {
                f.append(i, &spaces(expected));
            } else {
                f.replace(i + 1, spaces(expected));
            }
        }

        if let (Some(close), Some(open)) = (paren_closer, opener) {
            self.space_before_opener(f, close, open, is_alternative);
        }

        if let Some(open) = opener {
            break_after_opener(f, open);
        } else if code(i) == "while"
            && let Some(close) = paren_closer
            && f.next_effective(close + 1).is_some_and(|n| code(n) == ";")
            && found_spaces(f, close + 1) != Some(0)
        {
            f.clear(close + 1);
        }

        let Some(closer) = closer_before(f, i) else {
            return;
        };
        let found = spaces_behind(f, closer, i);
        if found == Some(1) || has_comment(f, closer, i) {
            return;
        }
        if found == Some(0) {
            f.append(closer, b" ");
        } else {
            f.replace(closer + 1, b" ");
        }
    }

    fn space_before_opener(&self, f: &PhpcsFixer, closer: usize, opener: usize, is_colon: bool) {
        let expected = if is_colon {
            self.required_spaces_before_colon
        } else {
            1
        };
        let content: Vec<u8> = (closer + 1..opener)
            .flat_map(|j| f.content(j).to_vec())
            .collect();
        let is_blank = trim(&content).is_empty();
        let has_newline = find(&content, f.eol).is_some();
        if is_blank && !has_newline && content.len() == expected {
            return;
        }
        let padding = spaces(expected);
        if closer + 1 == opener {
            f.append(closer, &padding);
            return;
        }
        f.changeset(|| {
            if is_blank {
                f.append(closer, &padding);
                if !content.is_empty() {
                    (closer + 1..opener).for_each(|j| f.clear(j));
                }
                return;
            }
            f.append(closer, &[&padding, f.content(opener)].concat());
            f.clear(opener);
            if f.line(opener) != f.line(closer)
                && let Some(next) = f.next_non_space(opener + 1)
                && f.line(next) != f.line(opener)
            {
                (opener + 1..next).for_each(|j| f.clear(j));
            }
        });
    }
}

/// The body starts on the line after its opener.
fn break_after_opener(f: &PhpcsFixer, opener: usize) {
    let is_skipped = |j: usize| {
        f.is_space(j)
            || f.kind(j) == Kind::InlineHtml && trim(f.content(j)).is_empty()
            || f.line(j) == f.line(opener) && (f.is_empty(j) || f.kind(j) == Kind::CloseTag)
    };
    let next = (opener + 1..f.len())
        .find(|&j| !is_skipped(j))
        .unwrap_or(f.len() - 1);
    if f.line(next) != f.line(opener) {
        return;
    }
    f.changeset(|| {
        (opener + 1..next)
            .take_while(|&j| trim(f.content(j)).is_empty())
            .for_each(|j| f.clear(j));
        f.append(opener, f.eol);
    });
}
