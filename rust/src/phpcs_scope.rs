//! PHP_CodeSniffer's scope map: the scope_opener and scope_closer its tokenizer
//! gives each "if", "function", "case", ... Port of blink's `phpcsScope`.

use crate::phpcs_file::PhpcsFile;
use crate::token::Kind;

/// The type of a token: a keyword or punctuation in lower case, or a name like
/// "whitespace". Types that no scope depends on are "other".
pub type Code = &'static str;

#[derive(Clone, Copy, Default)]
pub struct Scope {
    /// The token the scope belongs to.
    pub condition: Option<usize>,
    pub opener: Option<usize>,
    pub closer: Option<usize>,
}

pub struct PhpcsScopes {
    pub codes: Vec<Code>,
    pub scopes: Vec<Scope>,
    /// The ")" of a keyword with parentheses.
    paren_closers: Vec<Option<usize>>,
    /// The keyword of a "(".
    paren_owners: Vec<Option<usize>>,
    /// The innermost "(" that holds the token.
    parens: Vec<Option<usize>>,
    /// Condition, opener and closer of each scope.
    bodies: Vec<(usize, usize, usize)>,
    /// The "case" statements that got a braced block as their scope.
    case_blocks: Vec<CaseBlock>,
}

struct CaseBlock {
    case: usize,
    close: usize,
    /// The closer that the "case" had before.
    old_close: usize,
}

/// A scope around a token.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Condition {
    pub keyword: usize,
    /// PHP::processAdditional puts an index in the place of the keyword.
    is_index: bool,
}

pub struct LevelMap {
    /// The scopes around each token, outermost first.
    pub conditions: Vec<Vec<Condition>>,
    /// How many there are. A closer that several scopes share can bring it out
    /// of step with the conditions.
    pub levels: Vec<isize>,
}

/// An entry of Tokenizer::$scopeOpeners.
struct Opener {
    start: &'static [Code],
    end: &'static [Code],
    /// Types that can share the closer.
    with: &'static [Code],
    strict: bool,
    shared: bool,
}

const CASE_ENDS: &[Code] = &["break", "return", "continue", "throw", "exit", "goto"];

/// Every keyword that the scope map looks at.
const KEYWORDS: &[Code] = &[
    "class",
    "interface",
    "trait",
    "enum",
    "namespace",
    "function",
    "if",
    "switch",
    "case",
    "declare",
    "default",
    "while",
    "else",
    "elseif",
    "for",
    "foreach",
    "do",
    "try",
    "catch",
    "finally",
    "use",
    "match",
    "break",
    "return",
    "continue",
    "throw",
    "goto",
    "endif",
    "endfor",
    "endforeach",
    "endwhile",
    "endswitch",
    "enddeclare",
    "const",
    "fn",
    "array",
    "list",
    "isset",
    "empty",
    "unset",
];

/// Every punctuation that the scope map looks at.
const PUNCTUATION: &[Code] = &[
    "(", ")", ";", "->", ",", "{", "}", "[", "]", ":", "=", "=>", "$", "?->", "&=", "|=", ".=",
    "/=", "-=", "**=", "%=", "*=", "+=", "^=", "<<=", ">>=", "??=",
];

fn opener(code: Code) -> Option<Opener> {
    let entry = |start, end, with, strict, shared| {
        Some(Opener {
            start,
            end,
            with,
            strict,
            shared,
        })
    };
    let alternative = |end| entry(&["{", ":"], end, &[], false, false);
    match code {
        "try" | "catch" | "finally" | "interface" | "function" | "class" | "trait" | "enum"
        | "do" | "match" => entry(&["{"], &["}"], &[], true, false),
        "use" | "namespace" => entry(&["{"], &["}"], &[], false, false),
        "for" => alternative(&["}", "endfor"]),
        "foreach" => alternative(&["}", "endforeach"]),
        "declare" => alternative(&["}", "enddeclare"]),
        "while" => alternative(&["}", "endwhile"]),
        "if" | "elseif" => alternative(&["}", "endif", "else", "elseif"]),
        "else" => alternative(&["}", "endif"]),
        "switch" => entry(&["{", ":"], &["}", "endswitch"], &[], true, false),
        "case" => entry(
            &[":", ";", "close_tag"],
            CASE_ENDS,
            &["default", "case", "switch"],
            true,
            true,
        ),
        "default" => entry(
            &[":", ";", "close_tag"],
            CASE_ENDS,
            &["case", "switch"],
            true,
            true,
        ),
        "start_heredoc" => entry(&["start_heredoc"], &["end_heredoc"], &[], true, false),
        _ => None,
    }
}

/// Tokens::SCOPE_OPENERS.
pub fn opens_scope(code: Code) -> bool {
    code != "start_heredoc" && opener(code).is_some()
}

fn ends_scope(code: Code) -> bool {
    matches!(
        code,
        "}" | "endif" | "endfor" | "endforeach" | "endwhile" | "endswitch" | "enddeclare" | "break"
    )
}

fn has_parens(code: Code) -> bool {
    matches!(
        code,
        "function"
            | "use"
            | "while"
            | "for"
            | "foreach"
            | "switch"
            | "if"
            | "elseif"
            | "catch"
            | "declare"
            | "match"
            | "array"
            | "list"
            | "isset"
            | "empty"
            | "unset"
            | "exit"
    )
}

/// A "{" after this belongs to an expression.
fn continues_in_brace(code: Code) -> bool {
    matches!(code, "$" | "variable" | "->" | "?->" | "," | "(" | "=>") || code.ends_with('=')
}

impl PhpcsScopes {
    pub fn new(f: &PhpcsFile) -> Self {
        let mut map = Self::map(f);
        map.fix_cases(f);
        for (i, scope) in map.scopes.iter().enumerate() {
            if scope.condition == Some(i)
                && let (Some(open), Some(close)) = (scope.opener, scope.closer)
                && i < open
                && open < close
            {
                map.bodies.push((i, open, close));
            }
        }
        map.map_arrows(f);
        map
    }

    /// Tokenizer::createScopeMap, before PHP::processAdditional.
    fn map(f: &PhpcsFile) -> Self {
        let len = f.len();
        let mut map = PhpcsScopes {
            codes: codes(f),
            scopes: vec![Scope::default(); len],
            paren_closers: vec![None; len],
            paren_owners: vec![None; len],
            parens: vec![None; len],
            bodies: Vec::new(),
            case_blocks: Vec::new(),
        };
        map.mark_inline_elses(f);
        map.map_parens(f);
        let mut i = 0;
        while i < len {
            if opener(map.codes[i]).is_some() && map.scopes[i].condition.is_none() {
                i = map.map_scope(f, i, 1, &mut 0);
            }
            i += 1;
        }
        map
    }

    /// Tokenizer::createLevelMap, with the changes of PHP::processAdditional.
    pub fn level_map(f: &PhpcsFile) -> LevelMap {
        let map = Self::map(f);
        let closer = |open: usize| map.scopes[open].closer;
        let shares = |a: usize, b: usize| {
            opener(map.codes[a]).is_some_and(|entry| entry.with.contains(&map.codes[b]))
        };
        let first_end = |i: usize| opener(map.codes[i]).map(|entry| entry.end[0]);
        let mut levels = vec![0; f.len()];
        let mut all = vec![Vec::new(); f.len()];
        let mut next_index = vec![0; f.len()];
        let mut level = 0;
        let mut index = 0;
        let mut conditions: Vec<Condition> = Vec::new();
        let mut open_scopes: Vec<usize> = Vec::new();
        let mut last = None;
        for i in 0..f.len() {
            levels[i] = level;
            all[i].clone_from(&conditions);
            next_index[i] = index;
            let Some(condition) = map.scopes[i].condition else {
                continue;
            };
            if map.scopes[i].opener == Some(i) {
                if let Some(last) = last
                    && closer(last) == closer(i)
                    && let Some(other) = map.scopes[last].condition
                    && shares(condition, other)
                    && first_end(condition) == first_end(other)
                {
                    levels[condition..=i].iter_mut().for_each(|l| *l -= 1);
                    for held in &mut all[condition..=i] {
                        held.retain(|c| c.keyword != other);
                    }
                    conditions.retain(|c| c.keyword != other);
                    open_scopes.retain(|&open| open != last);
                    level -= 1;
                }
                level += 1;
                if !conditions.iter().any(|c| c.keyword == condition) {
                    conditions.push(Condition {
                        keyword: condition,
                        is_index: false,
                    });
                    index = index.max(condition + 1);
                }
                last = Some(i);
                if !open_scopes.contains(&i) {
                    open_scopes.push(i);
                }
                continue;
            }
            if last.and_then(closer) != Some(i) {
                continue;
            }
            for _ in open_scopes
                .clone()
                .iter()
                .filter(|&&o| closer(o) == Some(i))
            {
                let Some(open) = open_scopes.pop() else {
                    break;
                };
                last = open_scopes.last().copied();
                let old = conditions.pop().map(|c| c.keyword);
                if old.is_some_and(|old| old + 1 == index) {
                    index -= 1;
                }
                let is_same = old.is_some_and(|old| {
                    map.codes[old] == map.codes[condition] || shares(old, condition)
                });
                if !is_same {
                    levels[open + 1..=i].iter_mut().for_each(|l| *l -= 1);
                    let owner = map.scopes[open].condition;
                    for held in &mut all[open + 1..=i] {
                        held.retain(|c| Some(c.keyword) != owner);
                    }
                }
                level -= 1;
                levels[i] = level;
                all[i].clone_from(&conditions);
                next_index[i] = index;
            }
        }
        for block in &f.scopes().case_blocks {
            all[block.old_close].push(Condition {
                keyword: next_index[block.old_close],
                is_index: true,
            });
            next_index[block.old_close] += 1;
            for held in all.iter_mut().take(block.old_close).skip(block.close) {
                held.retain(|c| c.is_index || map.codes[c.keyword] != map.codes[block.case]);
            }
        }
        LevelMap {
            conditions: all,
            levels,
        }
    }

    /// Retags the ":" of a ternary.
    fn mark_inline_elses(&mut self, f: &PhpcsFile) {
        let mut ternaries = Vec::new();
        for (i, code) in self.codes.iter_mut().enumerate() {
            if is_inline_then(f, i) {
                ternaries.push(i);
            } else if f.is(i, b":")
                && let Some(&then) = ternaries.last()
                && is_inline_else(f, i, then)
            {
                ternaries.pop();
                *code = "inline_else";
            }
        }
    }

    fn map_parens(&mut self, f: &PhpcsFile) {
        let mut stack: Vec<usize> = Vec::new();
        for (i, t) in f.toks.iter().enumerate() {
            if f.is(i, b")") && stack.last().is_some_and(|&open| t.partner == Some(open)) {
                stack.pop();
            }
            self.parens[i] = stack.last().copied();
            if f.is(i, b"(") && t.partner.is_some() {
                stack.push(i);
            }
            let code = self.codes[i];
            if !has_parens(code) {
                continue;
            }
            let is_name = |j| code == "function" && (self.codes[j] == "string" || f.is(j, b"&"));
            let open = (i + 1..f.len()).find(|&j| !f.is_empty(j) && !is_name(j));
            if let Some(open) = open.filter(|&j| f.is(j, b"("))
                && let Some(close) = f.partner(open)
            {
                self.paren_closers[i] = Some(close);
                self.paren_owners[open] = Some(i);
            }
        }
    }

    fn set(&mut self, i: usize, condition: usize, opener: usize, closer: usize) {
        self.scopes[i] = Scope {
            condition: Some(condition),
            opener: Some(opener),
            closer: Some(closer),
        };
    }

    /// Tokenizer::recurseScopeMap. Returns the token to go on after.
    fn map_scope(
        &mut self,
        f: &PhpcsFile,
        start: usize,
        mut depth: usize,
        ignore: &mut usize,
    ) -> usize {
        let code = self.codes[start];
        let Some(current) = opener(code) else {
            return start;
        };
        let mut open = current.start.contains(&code).then_some(start);
        let mut start_line = f.line(start);
        let original_ignore = *ignore;
        let mut i = start;
        loop {
            i += 1;
            if i >= f.len() {
                return start;
            }
            let token = self.codes[i];
            let ends = current.end.contains(&token);
            if open.is_none() {
                if matches!(code, "if" | "else" | "use") && matches!(token, ";" | "close_tag") {
                    return i;
                }
                if *ignore == 0 && token == "}" && ends {
                    return i - 1;
                }
            }
            if let Some(scope_open) = open
                && ends
                && (self.scopes[i].opener.is_none() || current.shared)
            {
                if *ignore > 0 && token == "}" {
                    *ignore -= 1;
                    continue;
                }
                // a "{" only takes a "}"
                if self.codes[scope_open] != "{" || token == "}" {
                    let close = i;
                    if matches!(code, "if" | "elseif") && matches!(token, "else" | "elseif") {
                        i = self.map_scope(f, i, depth + 1, ignore);
                        let other = self.scopes[close].opener;
                        if other.is_none_or(|o| self.codes[o] != self.codes[scope_open]) {
                            continue;
                        }
                    } else {
                        self.set(close, start, scope_open, close);
                    }
                    self.set(start, start, scope_open, close);
                    self.set(scope_open, start, scope_open, close);
                    if current.shared {
                        *ignore = original_ignore;
                        return scope_open;
                    }
                    if close == i && opener(token).is_some() {
                        self.scopes[close].condition = None;
                        return i - 1;
                    }
                    return i;
                }
            }
            if let Some(next) = opener(token) {
                if open.is_none() {
                    if token == "use" {
                        continue;
                    }
                    if (token == "function" && code != "function") || token == "class" {
                        i = match self.scopes[i].closer {
                            Some(close) => close,
                            None => self.map_scope(f, i, depth + 1, ignore),
                        };
                        continue;
                    }
                    if matches!(code, "if" | "elseif" | "else")
                        && matches!(token, "else" | "elseif")
                    {
                        return i - 1;
                    }
                    return start;
                }
                if self.scopes[i].condition.is_some() {
                    if !next.shared
                        && let Some(close) = self.scopes[i].closer
                    {
                        i = close;
                    }
                    continue;
                }
                let has_braces = next.end.contains(&"}");
                let old_ignore = *ignore;
                if has_braces {
                    *ignore = 0;
                }
                let old_depth = depth;
                if next.shared && next.with.contains(&code) {
                    depth -= 1;
                }
                if depth > 50 {
                    return f.len();
                }
                i = self.map_scope(f, i, depth + 1, ignore);
                depth = old_depth;
                if has_braces {
                    *ignore = old_ignore;
                }
            }
            if current.start.contains(&token) && open.is_none() {
                if token == "{" {
                    let in_parens = self.paren_closers[start].is_some_and(|close| i < close);
                    let before = f.prev_effective(i).unwrap_or(0);
                    if in_parens || continues_in_brace(self.codes[before]) {
                        *ignore += 1;
                    }
                }
                if (*ignore == 0 || token != "{") && self.parens[i] == self.parens[start] {
                    open = Some(i);
                }
            } else if token == ";"
                && open.is_none()
                && self.paren_closers[start].is_none_or(|close| i > close)
            {
                return i - 1;
            } else if token == "(" {
                if self.paren_owners[i].is_some_and(|owner| opens_scope(self.codes[owner]))
                    && let Some(close) = f.partner(i)
                {
                    start_line = f.line(close);
                }
            } else if token == "{" && open.is_some() {
                *ignore += 1;
            } else if token == "}" && *ignore > 0 {
                *ignore -= 1;
            } else if let Some(scope_open) = open {
                if token != "break" && ends_scope(token) && self.scopes[i].condition.is_none() {
                    if *ignore > 0 {
                        *ignore -= 1;
                    } else {
                        self.set(start, start, scope_open, i);
                        self.set(scope_open, start, scope_open, i);
                        return i - 1;
                    }
                }
            } else if f.toks.get(i).is_some_and(|t| t.line >= start_line + 30)
                && !matches!(self.codes[i - 1], "whitespace" | "comment")
                && !current.strict
            {
                return start;
            }
        }
    }

    /// The backward pass of PHP::processAdditional: a "case" whose body is a
    /// braced block gets that block as its scope.
    fn fix_cases(&mut self, f: &PhpcsFile) {
        for i in (0..f.len()).rev() {
            let Scope {
                condition,
                opener: Some(open),
                closer,
            } = self.scopes[i]
            else {
                continue;
            };
            if condition.is_none() {
                self.scopes[i].condition = self.scopes[open].condition;
            }
            if !matches!(self.codes[i], "case" | "default") {
                continue;
            }
            let Some(first) = f.next_effective(open + 1) else {
                continue;
            };
            if matches!(self.codes[first], "case" | "default") {
                self.scopes[i].closer = self.scopes[first].closer;
                continue;
            }
            let (Some(close), Some(new_close)) = (closer, f.partner(first)) else {
                continue;
            };
            if self.codes[first] != "{" || self.scopes[first].condition.is_some() {
                continue;
            }
            self.case_blocks.push(CaseBlock {
                case: i,
                close: new_close,
                old_close: close,
            });
            for j in [i, first, new_close] {
                self.set(j, i, first, new_close);
            }
            if self.scopes[open].condition == Some(i) {
                self.scopes[open] = Scope::default();
            }
            if self.scopes[close].condition == Some(i) {
                self.scopes[close] = Scope::default();
            } else if let Some(condition) = self.scopes[close].condition {
                let from = self.scopes[condition].opener.map_or(0, |o| o + 1);
                for scope in self.scopes.iter_mut().take(close).skip(from) {
                    if scope.closer == Some(close) {
                        scope.closer = Some(new_close);
                    }
                }
            }
        }
    }

    /// Gives arrow functions their scope and retags their "=>" and those of match
    /// arms, as PHP::processAdditional does at its end.
    fn map_arrows(&mut self, f: &PhpcsFile) {
        for i in (0..f.len()).rev() {
            if !f.is_keyword(i, b"fn") {
                continue;
            }
            let Some(end) = f.arrow_end(i) else {
                continue;
            };
            let is_arrow = |j: &usize| f.is(*j, b"=>") && self.parens[*j] == self.parens[i];
            let arrow = (i + 1..end).find(is_arrow).unwrap_or(end);
            self.codes[arrow] = "fn_arrow";
            for j in [i, arrow, end] {
                self.set(j, i, arrow, end);
            }
        }
        for &(condition, open, close) in &self.bodies {
            if self.codes[condition] != "match" {
                continue;
            }
            let mut i = open + 1;
            while i < close {
                if self.codes[i] == "fn" && self.scopes[i].closer.is_some_and(|end| end > i) {
                    i = self.scopes[i].closer.unwrap_or(i);
                } else if f.is_any(i, &[b"(", b"[", b"{"]) {
                    i = f.closer(i).unwrap_or(i);
                } else if f.is(i, b"=>") {
                    self.codes[i] = "match_arrow";
                }
                i += 1;
            }
        }
    }

    /// The keywords whose scopes hold the token, outermost first.
    pub fn conditions(&self, i: usize) -> Vec<usize> {
        let before = self
            .bodies
            .partition_point(|&(condition, ..)| condition < i);
        let holds = |&&(_, open, close): &&(usize, usize, usize)| open < i && i < close;
        let bodies = self.bodies[..before].iter().filter(holds);
        bodies.map(|&(condition, ..)| condition).collect()
    }

    /// The innermost "(" that holds the token.
    pub fn paren(&self, i: usize) -> Option<usize> {
        self.parens[i]
    }

    /// The keyword of the "(".
    pub fn paren_owner(&self, open: usize) -> Option<usize> {
        self.paren_owners[open]
    }

    /// The ")" of a keyword with parentheses.
    pub fn paren_closer(&self, i: usize) -> Option<usize> {
        self.paren_closers[i]
    }

    fn ends_statement(&self, i: usize) -> bool {
        matches!(
            self.codes[i],
            "close_tag" | ":" | "," | "=>" | "match_arrow" | ";"
        )
    }

    /// File::findStartOfStatement.
    pub fn start_of_statement(&self, f: &PhpcsFile, start: usize) -> usize {
        self.start_of_statement_over(f, start, &[])
    }

    /// The start of the statement, which tokens of the types in over do not end.
    pub fn start_of_statement_over(&self, f: &PhpcsFile, mut start: usize, over: &[Code]) -> usize {
        let ends = |i: usize| self.ends_statement(i) && !over.contains(&self.codes[i]);
        if let Some(&condition) = self.conditions(start).last()
            && self.codes[condition] == "match"
            && self.parens[condition] == self.parens[start]
            && let Some(first) = self.start_of_arm(f, start, condition)
        {
            return first;
        }
        while start > 0 && (ends(start) || self.scopes[start].closer == Some(start)) {
            start = self.scopes[start].condition.unwrap_or(start - 1);
        }
        let mut last = start;
        let mut i = start + 1;
        while i > 0 {
            i -= 1;
            let code = self.codes[i];
            let closes_body = self.scopes[i].closer == Some(i)
                && !CASE_ENDS.contains(&code)
                && !matches!(code, ")" | "end_heredoc");
            if matches!(code, "{" | "[" | "(" | "open_tag") || ends(i) || closes_body {
                return last;
            }
            if code == "close_use_group" || f.is_any(i, &[b"]", b"}", b")"]) {
                i = f.partner(i).unwrap_or(i);
            }
            if !f.is_empty(i) {
                last = i;
            }
        }
        0
    }

    fn start_of_arm(&self, f: &PhpcsFile, start: usize, condition: usize) -> Option<usize> {
        let open = self.scopes[condition].opener?;
        let mut comma = None;
        let mut i = start;
        let mut before = open;
        while i > open {
            if i != start && self.codes[i] == "match_arrow" {
                before = comma.unwrap_or(i);
                break;
            }
            if i != start && self.codes[i] == "," {
                comma = Some(i);
            } else if f.is_any(i, &[b"]", b"}", b")"]) {
                i = f.partner(i).unwrap_or(i);
            } else if f.is_any(i, &[b"[", b"{"]) && f.partner(i).is_some_and(|close| close > start)
            {
                return None;
            }
            i -= 1;
        }
        Some(f.next_effective(before + 1).unwrap_or(start))
    }

    /// File::findEndOfStatement.
    pub fn end_of_statement(&self, f: &PhpcsFile, start: usize) -> usize {
        self.find_end(f, start, false)
    }

    /// The end of the argument that starts at start, which can have a name.
    pub fn end_of_argument(&self, f: &PhpcsFile, start: usize) -> usize {
        self.find_end(f, start, true)
    }

    fn find_end(&self, f: &PhpcsFile, mut start: usize, ignores_colons: bool) -> usize {
        let is_match = |&condition: &usize| self.codes[condition] == "match";
        if self.codes[start] != "match_arrow"
            && let Some(condition) = self.conditions(start).into_iter().find(is_match)
            && let Some(open) = self.scopes[condition].opener
            && let Some(close) = self.scopes[condition].closer
        {
            let arrow = (open..start)
                .rev()
                .find(|&i| self.codes[i] == "match_arrow");
            let is_condition =
                arrow.is_none_or(|arrow| (arrow + 1..start).any(|i| self.codes[i] == ","));
            if is_condition {
                let next = (start + 1..close).find(|&i| self.codes[i] == "match_arrow");
                start = next.unwrap_or(start);
            }
        }
        let mut last = start;
        let mut i = start;
        while i < f.len() {
            let code = self.codes[i];
            if i != start {
                match code {
                    ")" | "]" | "}" | "open_tag" | "close_tag" => return last,
                    "," | "=>" | ";" => return i,
                    ":" if !ignores_colons => return i,
                    _ => {}
                }
            }
            let scope = self.scopes[i];
            if let Some(close) = scope.closer
                && (scope.opener == Some(i) || scope.condition == Some(i))
                && close != i
            {
                if code == "fn" {
                    last = close;
                    i = close;
                    continue;
                }
                if i == start && opens_scope(code) {
                    return close;
                }
                i = close;
            } else if code == "open_use_group" || f.is_any(i, &[b"[", b"{", b"("]) {
                i = f.closer(i).unwrap_or(i);
            }
            if !f.is_empty(i) {
                last = i;
            }
            i += 1;
        }
        f.len() - 1
    }
}

fn codes(f: &PhpcsFile) -> Vec<Code> {
    let has_enum = (0..f.len()).any(|i| f.is_keyword(i, b"enum"));
    let mut codes: Vec<Code> = Vec::with_capacity(f.len());
    let mut in_use_group = false;
    for i in 0..f.len() {
        let mut code = code(f, &codes, i, has_enum);
        match code {
            "open_use_group" => in_use_group = true,
            "close_use_group" => in_use_group = false,
            // "use function" imports a function
            "function" | "const" => {
                let before = f.prev_effective(i);
                if in_use_group || before.is_some_and(|p| f.is_keyword(p, b"use")) {
                    code = "string";
                }
            }
            _ => {}
        }
        codes.push(code);
    }
    codes
}

fn code(f: &PhpcsFile, codes: &[Code], i: usize, has_enum: bool) -> Code {
    let t = &f.toks[i];
    let known = |codes: &[Code], v: &[u8]| {
        let found = codes.iter().find(|c| c.as_bytes() == v);
        found.copied().unwrap_or("other")
    };
    match t.kind {
        Kind::Whitespace => "whitespace",
        Kind::Comment | Kind::DocComment => "comment",
        Kind::OpenTag => "open_tag",
        Kind::CloseTag => "close_tag",
        Kind::InlineHtml => "inline_html",
        Kind::Variable => "variable",
        Kind::Punct => {
            let opens_group = |p: usize| f.orig(p).ends_with(b"\\");
            if *f.orig(i) == *b"{"
                && t.partner.is_some()
                && f.prev_effective(i).is_some_and(opens_group)
            {
                return "open_use_group";
            }
            if *f.orig(i) == *b"}"
                && t.partner
                    .is_some_and(|open| codes[open] == "open_use_group")
            {
                return "close_use_group";
            }
            known(PUNCTUATION, f.orig(i))
        }
        Kind::String if t.heredoc => {
            let is_heredoc = |j: usize| f.toks.get(j).is_some_and(|t| t.heredoc);
            if i == 0 || !is_heredoc(i - 1) {
                "start_heredoc"
            } else if !is_heredoc(i + 1) {
                "end_heredoc"
            } else {
                "other"
            }
        }
        Kind::Ident => {
            let name = f.orig(i).strip_prefix(b"\\").unwrap_or(f.orig(i));
            let is_exit = name.eq_ignore_ascii_case(b"exit") || name.eq_ignore_ascii_case(b"die");
            let is_member = |p: usize| {
                f.is(p, b"->") || f.is(p, b"?->") || f.is(p, b"::") || f.is_keyword(p, b"function")
            };
            if is_exit && !f.prev_effective(i).is_some_and(is_member) {
                return "exit";
            }
            "string"
        }
        Kind::Keyword => match known(KEYWORDS, &f.orig(i).to_ascii_lowercase()) {
            "default" if is_match_default(f, i) => "match_default",
            "case" if has_enum && is_enum_case(f, i) => "enum_case",
            code => code,
        },
        _ => "other",
    }
}

fn is_match_default(f: &PhpcsFile, i: usize) -> bool {
    (i + 1..f.len())
        .find(|&j| !f.is_empty(j) && !f.is(j, b","))
        .is_some_and(|j| f.is(j, b"=>"))
}

fn is_enum_case(f: &PhpcsFile, i: usize) -> bool {
    let owner = f.bodies(i).next().and_then(|open| f.brace_owner(open));
    f.is_keyword(owner, b"enum")
}

/// The "?" at i belongs to a ternary, not to a nullable type.
pub fn is_inline_then(f: &PhpcsFile, i: usize) -> bool {
    if !f.is(i, b"?") {
        return false;
    }
    // the "?" that starts a return type is nullable whatever follows: "): ?static"
    let colon = f.prev_effective(i).filter(|&colon| f.is(colon, b":"));
    if colon.is_some_and(|colon| f.is(f.prev_effective(colon), b")")) {
        return false;
    }
    // PHP has tokens of their own for these
    let is_magic = |v: &[u8]| {
        matches!(
            v.to_ascii_lowercase().as_slice(),
            b"__dir__"
                | b"__file__"
                | b"__line__"
                | b"__class__"
                | b"__function__"
                | b"__method__"
                | b"__namespace__"
                | b"__trait__"
                | b"__property__"
        )
    };
    if f.is_keyword(f.prev_effective(i), b"const") {
        return false;
    }
    let mut is_named = false;
    for j in i + 1..f.len() {
        if f.is_empty(j) {
            continue;
        }
        let t = &f.toks[j];
        if (t.kind == Kind::Ident && !is_magic(f.orig(j)))
            || f.is_keyword(j, b"array")
            || f.is_keyword(j, b"namespace")
            || f.is(j, b"\\")
        {
            is_named = true;
            continue;
        }
        if !is_named {
            return !f.is_keyword(j, b"callable");
        }
        return f.is(j, b"::") || f.is(j, b"(") || f.is(j, b":") || is_inline_then_before(f, i);
    }
    true
}

/// Settles a "?" followed by a name by what precedes it: a declaration makes
/// it a nullable type, the start of an expression a ternary.
fn is_inline_then_before(f: &PhpcsFile, i: usize) -> bool {
    let mut previous = None;
    let mut last_seen = None;
    for j in (0..i).rev() {
        if f.is_keyword(j, b"static") && f.is_any(last_seen, &[b"::", b"("]) {
            last_seen = Some(j);
            continue;
        }
        if previous.is_none() && !f.is_empty(j) {
            if f.is(j, b":") || f.is(j, b",") || f.kind(j) == Kind::AttributeEnd {
                return false;
            }
            previous = Some(j);
        }
        if f.is_any_keyword(
            j,
            &[
                b"function",
                b"fn",
                b"public",
                b"protected",
                b"private",
                b"abstract",
                b"static",
                b"final",
                b"var",
                b"readonly",
            ],
        ) {
            return false;
        }
        if f.kind(j) == Kind::OpenTag || f.is_any(j, &[b"=>", b"=", b"{", b";"]) {
            return true;
        }
        if !f.is_empty(j) {
            last_seen = Some(j);
        }
    }
    false
}

fn is_inline_else(f: &PhpcsFile, i: usize, then: usize) -> bool {
    if let Some(p) = f.prev_effective(i) {
        // a named argument
        if f.kind(p) == Kind::Ident
            && f.prev_effective(p)
                .is_some_and(|pp| f.is(pp, b"(") || f.is(pp, b","))
        {
            return false;
        }
        // a return type
        if f.is(p, b")")
            && let Some(open) = f.partner(p)
        {
            let owner = (1..open)
                .rev()
                .find(|&j| !f.is_empty(j) && f.kind(j) != Kind::Ident)
                .unwrap_or(0);
            if f.is_keyword(owner, b"function")
                || f.is_keyword(owner, b"fn")
                || f.is_keyword(owner, b"use")
            {
                return false;
            }
        }
    }
    for j in (then + 1..=i).rev() {
        if f.is_keyword(j, b"case") || f.is_keyword(j, b"default") {
            return false;
        }
        if f.is(j, b";") || f.is(j, b"{") || f.is(j, b"}") {
            break;
        }
    }
    true
}
