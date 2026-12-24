use super::blank_line_between_import_groups::{ImportKind, import};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::option_values::config_int;
use crate::phpcs::line_end;
use crate::statements::{breaks_between, with_joined_space};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Sets the blank lines before the first import, after the last one and between
/// imports of other kinds: 1, 1 and 0 unless set.
#[derive(Clone, Copy)]
pub struct UseSpacing {
    pub before: i64,
    pub between: i64,
    pub after: i64,
}

impl Default for UseSpacing {
    fn default() -> Self {
        UseSpacing {
            before: 1,
            between: 0,
            after: 1,
        }
    }
}

/// The line breaks that make so many blank lines.
fn breaks(lines: i64) -> usize {
    (lines + 1).max(0) as usize
}

impl Fixer for UseSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Namespaces\UseSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Namespaces/UseSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(UseSpacing {
            before: config_int(options, "linesCountBeforeFirstUse", self.before),
            between: config_int(options, "linesCountBetweenUseTypes", self.between),
            after: config_int(options, "linesCountAfterLastUse", self.after),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let mut gaps = Vec::new();
            for imports in imports(s) {
                gaps.extend(gap_before(s, &imports[0], breaks(self.before)));
                gaps.extend(gap_after(
                    s,
                    &imports[imports.len() - 1],
                    breaks(self.after),
                ));
                gaps.extend(gaps_between(s, &imports, breaks(self.between)));
            }
            gaps.sort_unstable();
            let eol = line_end(s);
            for &(end, breaks) in gaps.iter().rev() {
                let space = Token::new(Kind::Whitespace, eol.repeat(breaks));
                let has_space = s.kind(end + 1) == Kind::Whitespace;
                if has_space && breaks == 0 {
                    s.remove_at(end + 1);
                } else if has_space {
                    s.set(end + 1, space);
                } else if breaks > 0 {
                    s.insert_at(end + 1, space);
                }
            }
            !gaps.is_empty()
        })
    }
}

struct Import {
    start: usize,
    end: usize,
    kind: ImportKind,
}

/// A token and the number of line breaks to put after it.
type Gap = (usize, usize);

/// The imports of each namespace or part of the file after an open tag.
fn imports(s: &Stream) -> Vec<Vec<Import>> {
    let mut out: Vec<Vec<Import>> = Vec::new();
    let mut is_new = true;
    for start in 0..s.len() {
        if s.kind(start) == Kind::OpenTag || s.is_keyword(Some(start), b"namespace") {
            is_new = true;
        } else if let Some((end, kind)) = import(s, start) {
            // Slevomat only knows "function" and "const" in lower case
            let word = s.next_meaningful(start).map(|word| &s.at(word).value[..]);
            let kind = match word {
                Some(b"function" | b"const") => kind,
                _ => ImportKind::Class,
            };
            let import = Import { start, end, kind };
            match out.last_mut().filter(|_| !is_new) {
                Some(imports) => imports.push(import),
                None => out.push(vec![import]),
            }
            is_new = false;
        }
    }
    out
}

fn touches(s: &Stream, comment: usize, next: usize) -> bool {
    s.at(comment).is_comment()
        && breaks_between(s, comment, next) == 1
        && (s.kind(comment) == Kind::DocComment || !s.at(comment).has_newline())
}

/// The first of the comments right above the token at i, or i.
fn with_comments(s: &Stream, i: usize) -> usize {
    let mut first = i;
    while let Some(prev) = s
        .prev_non_whitespace(first)
        .filter(|&p| touches(s, p, first))
    {
        let is_first_on_line = s
            .prev_non_whitespace(prev)
            .is_none_or(|p| breaks_between(s, p, prev) > 0 || s.kind(p) == Kind::OpenTag);
        if !is_first_on_line {
            break;
        }
        first = prev;
        if s.kind(first) == Kind::DocComment {
            break;
        }
    }
    first
}

fn gap_before(s: &Stream, import: &Import, base: usize) -> Option<Gap> {
    let start = with_comments(s, import.start);
    let before = s.prev_non_whitespace(start)?;
    let wanted = base + usize::from(s.at(before).is_line_comment());
    let breaks = breaks_between(s, before, start);
    (breaks != base && breaks != wanted).then_some((before, wanted))
}

fn gap_after(s: &Stream, import: &Import, wanted: usize) -> Option<Gap> {
    let mut end = import.end;
    let mut after = s.next_non_whitespace(end)?;
    if s.kind(after) == Kind::Comment && breaks_between(s, end, after) < 2 {
        end = after;
        after = s.next_non_whitespace(end)?;
        while s.kind(after) == Kind::Comment && touches(s, end, after) {
            end = after;
            after = s.next_non_whitespace(end)?;
        }
    }
    (breaks_between(s, end, after) != wanted).then_some((end, wanted))
}

fn gaps_between(s: &Stream, imports: &[Import], between_kinds: usize) -> Vec<Gap> {
    let mut gaps = Vec::new();
    let mut follows_other_kind = false;
    for pair in imports.windows(2) {
        // Slevomat does not look at the gap after the first import of another kind
        let is_same_kind = pair[0].kind == pair[1].kind;
        let is_skipped = follows_other_kind;
        follows_other_kind = !is_same_kind && !is_skipped;
        if is_same_kind && is_skipped {
            continue;
        }
        let start = with_comments(s, pair[1].start);
        let Some(end) = s.prev_non_whitespace(start) else {
            continue;
        };
        // only comments may be between, code stays where it is
        let is_next = s.prev_meaningful(start) == Some(pair[0].end);
        let wanted = match is_same_kind {
            true => 1,
            false => between_kinds,
        };
        if is_next && breaks_between(s, end, start) != wanted {
            gaps.push((end, wanted));
        }
    }
    gaps
}
