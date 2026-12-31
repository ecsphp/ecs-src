use std::collections::{HashMap, HashSet};

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::TAB_WIDTH;
use crate::phpcs_file::{DocPart, PhpcsFile, ltrim, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_report::{parens, prev_in_statement};
use crate::phpcs_scope::{Code, Condition, LevelMap, PhpcsScopes, Scope, opens_scope};
use crate::sniff_options::{flag, int};
use crate::stream::Stream;
use crate::token::Kind;

/// Indents each line by at least 4 spaces per scope.
#[derive(Clone)]
pub struct ScopeIndentSniff {
    pub options: ScopeIndent,
}

impl Default for ScopeIndentSniff {
    fn default() -> Self {
        Self {
            options: ScopeIndent::new(true),
        }
    }
}

/// The options of the ScopeIndent sniffs.
#[derive(Clone)]
pub struct ScopeIndent {
    pub indent: isize,
    /// A line has to have the indentation of its scope, and no more.
    pub exact: bool,
    pub tab_indent: bool,
    indents_switch: bool,
    /// Lines that start with these keep their indentation.
    ignored: Vec<Code>,
}

impl ScopeIndent {
    pub(super) fn new(indents_switch: bool) -> Self {
        Self {
            indent: 4,
            exact: false,
            tab_indent: false,
            indents_switch,
            ignored: vec!["inline_html"],
        }
    }

    /// None for tokens to ignore that have no code here.
    pub(super) fn with_config(mut self, options: &Value) -> Option<Self> {
        self.indent = int(options, "indent", self.indent as i64) as isize;
        self.exact = flag(options, "exact", self.exact);
        self.tab_indent = flag(options, "tabIndent", self.tab_indent);
        if let Some(tokens) = options.get("ignoreIndentationTokens") {
            for token in tokens.as_strings()? {
                self.ignored.push(match token {
                    "T_COMMENT" => "comment",
                    "T_DOC_COMMENT_OPEN_TAG" => "doc_open",
                    "T_VARIABLE" => "variable",
                    "T_CLOSE_TAG" => "close_tag",
                    "T_INLINE_HTML" => "inline_html",
                    _ => {
                        options.refuse("ignoreIndentationTokens");
                        return None;
                    }
                });
            }
        }
        Some(self)
    }

    fn round_up(&self, v: isize) -> isize {
        if self.indent == 0 {
            return v;
        }
        (v + self.indent - 1).div_euclid(self.indent) * self.indent
    }

    fn round_down(&self, v: isize) -> isize {
        if self.indent == 0 {
            return v;
        }
        v.div_euclid(self.indent) * self.indent
    }

    /// The indentation of a line of a doc comment.
    fn doc_padding(&self, length: isize) -> Vec<u8> {
        let length = length.max(0) as usize;
        if !self.tab_indent {
            return spaces(length);
        }
        let tabs = length / TAB_WIDTH;
        [b"\t".repeat(tabs), spaces(length - tabs * TAB_WIDTH)].concat()
    }

    fn padding(&self, length: isize) -> Vec<u8> {
        if self.tab_indent && (length.max(0) as usize) < TAB_WIDTH {
            return Vec::new();
        }
        self.doc_padding(length)
    }
}

impl Fixer for ScopeIndentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\ScopeIndentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Generic/Sniffs/WhiteSpace/ScopeIndentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            options: self.options.clone().with_config(options)?,
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        indent(s, &self.options)
    }
}

pub(super) fn indent(s: &mut Stream, options: &ScopeIndent) -> bool {
    fix_file(s, |f| {
        let codes: Vec<Code> = (0..f.len()).map(|i| code(f, i)).collect();
        if let Some(start) = codes.iter().position(|&code| code == "open_tag") {
            Indenter::new(f, codes, start, options.clone()).run(start);
        }
    })
}

fn code(f: &PhpcsFile, i: usize) -> Code {
    let code = f.scopes().codes[i];
    match f.kind(i) {
        Kind::String if code == "other" && !f.toks[i].heredoc => {
            if f.toks[i].interpolated {
                "double_quoted_string"
            } else {
                "constant_string"
            }
        }
        Kind::DocComment => match f.doc(i) {
            Some(DocPart::Open) => "doc_open",
            _ => "doc",
        },
        Kind::OpenTag if f.orig(i).starts_with(b"<?=") => "open_tag_with_echo",
        Kind::Punct if f.is_short_array(i) => "open_short_array",
        Kind::Punct if f.is(i, b"]") && f.partner(i).is_some_and(|open| f.is_short_array(open)) => {
            "close_short_array"
        }
        Kind::Keyword if f.is_keyword(i, b"function") && f.is_closure(i) => "closure",
        Kind::Keyword if f.is_anonymous_class(i) => "anonymous_class",
        _ => code,
    }
}

/// The keyword of a "(", also of "isset(" and the like.
fn paren_owner(f: &PhpcsFile, codes: &[Code], open: usize) -> Option<usize> {
    const CALLS: &[&[u8]] = &[b"eval", b"isset", b"empty", b"unset", b"array", b"list"];
    f.scopes().paren_owner(open).or_else(|| {
        let mut before = f.prev_effective(open)?;
        if f.is(before, b"&") {
            before = f.prev_effective(before)?;
        }
        let is_call = || {
            let prev = f.prev_effective(before);
            CALLS.iter().any(|v| f.orig(before).eq_ignore_ascii_case(v))
                && !f.is_member_access(prev)
                && !f.is_keyword(prev, b"function")
        };
        let owns = matches!(codes[before], "fn" | "anonymous_class") || is_call();
        owns.then_some(before)
    })
}

/// The code at token should have this indentation, or more when not exact.
struct Check {
    token: Option<usize>,
    found: isize,
    expected: Option<isize>,
    is_exact: bool,
}

struct Indenter<'a> {
    f: &'a PhpcsFixer,
    codes: Vec<Code>,
    map: LevelMap,
    options: ScopeIndent,
    /// The indentation of the current scope.
    current: isize,
    /// By how much the sniff moved a token.
    moved: HashMap<usize, isize>,
    /// The indentation in the scope of an opener.
    indents: HashMap<usize, isize>,
    /// The closers of the scopes around, with their conditions.
    open_scopes: Vec<(usize, usize)>,
    /// The closers of the brackets so far; code in them can have any indentation.
    bracket_ends: HashSet<usize>,
    last_bracket_end: usize,
    last_open_tag: usize,
    last_close_tag: Option<usize>,
}

fn leading_space(v: &[u8]) -> isize {
    (v.len() - ltrim(v).len()) as isize
}

impl<'a> Indenter<'a> {
    fn new(f: &'a PhpcsFixer, codes: Vec<Code>, start: usize, options: ScopeIndent) -> Self {
        let line = f.first_on_line(start);
        let html = (line..=start).find(|&i| codes[i] == "inline_html");
        let first = f.content(html.unwrap_or(0));
        let current = if ltrim(first).is_empty() {
            f.column(start) as isize - 1
        } else {
            leading_space(first)
        };
        Indenter {
            f,
            codes,
            map: PhpcsScopes::level_map(f),
            options,
            current,
            moved: HashMap::new(),
            indents: HashMap::new(),
            open_scopes: Vec::new(),
            bracket_ends: HashSet::new(),
            last_bracket_end: 0,
            last_open_tag: start,
            last_close_tag: None,
        }
    }

    fn run(&mut self, start: usize) {
        let mut i = start + 1;
        while i < self.f.len() {
            let token = self.check(i);
            i = match self.enter(token.unwrap_or(i), token.is_some()) {
                Some(next) => next + 1,
                None => return,
            };
        }
    }

    fn scope(&self, i: usize) -> Scope {
        self.f.scopes().scopes[i]
    }

    fn closes_scope(&self, i: usize) -> bool {
        self.scope(i).closer == Some(i)
    }

    fn conditions(&self, i: usize) -> &[Condition] {
        &self.map.conditions[i]
    }

    fn last_condition(&self, i: usize) -> Option<usize> {
        self.conditions(i).last().map(|c| c.keyword)
    }

    fn moved(&self, i: usize) -> isize {
        self.moved.get(&i).copied().unwrap_or(0)
    }

    /// Where the token starts after the changes so far.
    fn column(&self, i: usize) -> isize {
        self.f.column(i) as isize - 1 + self.moved(i)
    }

    /// The first token on the line up to i that is of none of the types.
    fn first_on_line(&self, i: usize, skipped: &[Code]) -> Option<usize> {
        (self.f.first_on_line(i)..=i).find(|&j| !skipped.contains(&self.codes[j]))
    }

    fn first_text(&self, i: usize) -> usize {
        self.first_on_line(i, &["whitespace"]).unwrap_or(0)
    }

    fn first_code(&self, i: usize) -> usize {
        self.first_on_line(i, &["whitespace", "inline_html"])
            .unwrap_or(0)
    }

    /// The first line of a string over several lines.
    fn first_line_of_string(&self, mut first: usize) -> usize {
        let is_string = |i: usize| self.codes[i] == "constant_string";
        while first > 0 && is_string(first) && is_string(first - 1) {
            first = self.first_text(first - 1);
        }
        first
    }

    fn statement_start(&self, i: usize, over: &[Code]) -> usize {
        self.f.scopes().start_of_statement_over(self.f, i, over)
    }

    fn holds_indented_code(&self, keyword: usize) -> bool {
        let code = self.codes[keyword];
        (matches!(code, "closure" | "anonymous_class") || opens_scope(code))
            && (code != "switch" || self.options.indents_switch)
    }

    fn note_bracket(&mut self, close: usize) {
        self.bracket_ends.insert(close);
        self.last_bracket_end = self.last_bracket_end.max(close);
    }

    /// Fixes the indentation when a line starts at i, and returns its first token.
    fn check(&mut self, i: usize) -> Option<usize> {
        let f = self.f;
        let mut check = Check {
            token: None,
            found: 0,
            expected: None,
            is_exact: false,
        };
        if f.is(i, b"(")
            && let Some(close) = f.partner(i)
        {
            self.note_bracket(close);
        }
        check.is_exact = self.options.exact && i >= self.last_bracket_end;
        if f.column(i) == 1 {
            if !ltrim(f.content(i)).is_empty() {
                check.token = Some(i);
                check.found = leading_space(f.content(i));
            } else if i + 1 < f.len() && f.line(i) == f.line(i + 1) {
                check.token = Some(i + 1);
                check.found = f.column(i + 1) as isize - 1;
            }
        }
        let first = check.token.unwrap_or(i);
        if f.is(first, b")") {
            self.close_parens(first, &mut check);
        }
        if self.codes[first] == "close_short_array" {
            self.close_array(first, &mut check);
        }
        if let Some(token) = check.token.filter(|_| !check.is_exact) {
            self.follow_moved_condition(token, &check);
        }
        if self.ends_scope(first, check.token.is_some()) {
            self.close_scope(first, &mut check);
        }
        if let Some(token) = check.token {
            self.check_keyword(token, &mut check);
            let expected = check.expected.unwrap_or(self.current);
            let is_wrong = check.found < expected || (check.is_exact && check.found != expected);
            if is_wrong && !self.options.ignored.contains(&self.codes[token]) {
                self.moved.insert(token, expected - check.found);
                self.indent(token, expected, expected - check.found);
            }
        }
        check.token
    }

    fn close_parens(&mut self, close: usize, check: &mut Check) {
        let f = self.f;
        let Some(mut open) = f.partner(close) else {
            return;
        };
        if f.line(close) == f.line(open) {
            return;
        }
        let around = f.scopes().paren(close);
        let has_owner = paren_owner(f, &self.codes, open).is_some();
        let mut condition = self
            .last_condition(close)
            .filter(|_| !has_owner || around.is_some())
            .unwrap_or(0);
        let paren = around.unwrap_or(0);
        if paren > condition {
            open = paren;
            condition = 0;
        } else if condition > 0 {
            open = condition;
        }
        check.is_exact = false;
        if condition > 0 {
            let in_tag = self.last_condition(self.last_open_tag) == Some(condition);
            let indent = if in_tag {
                let first = self.first_code(self.last_open_tag);
                Some(f.column(first) as isize - 1)
            } else {
                let opener = self.scope(condition).opener;
                opener.and_then(|opener| self.indents.get(&opener).copied())
            };
            if let Some(indent) = indent {
                self.current = indent + self.moved(condition);
                check.expected = Some(self.current);
                return;
            }
        }
        let mut first = self.first_text(open);
        check.expected = Some(self.column(first));
        if f.partner(close) == Some(first) && first > 0 && f.line(first - 1) == f.line(first) {
            first -= 1;
        }
        let start = self.statement_start(first, &[","]);
        if start != first {
            first = match self.first_on_line(start, &["whitespace", "inline_html"]) {
                Some(first) => self.first_code(self.statement_start(first, &[","])),
                None => start,
            };
        }
        if self.closes_scope(first) {
            if let Some(condition) = self.scope(first).condition {
                first = self.first_text(condition);
                self.current = self.column(first);
                if self.codes[condition] != "closure" {
                    self.current = self.options.round_up(self.current);
                }
                self.indents.insert(first, self.current);
            }
            return;
        }
        self.current = self.column(first);
        self.indents.insert(first, self.current);
    }

    fn close_array(&mut self, close: usize, check: &mut Check) {
        const OVER: &[Code] = &[",", "=>"];
        let f = self.f;
        let Some(open) = f.partner(close) else {
            return;
        };
        if f.line(close) == f.line(open) {
            return;
        }
        let mut first = self.first_text(open);
        check.is_exact = false;
        if first == open {
            first = first.saturating_sub(1);
        }
        let start = self.statement_start(first, OVER);
        if start != first {
            first = self.first_text(start);
            first = self.first_text(self.statement_start(first, OVER));
        } else if self.codes[first] == "whitespace" {
            first = f.next_non_space(first + 1).unwrap_or(0);
        }
        check.expected = Some(self.column(first));
        if !self.closes_scope(first) {
            self.current = self.column(first);
            self.indents.insert(first, self.current);
        } else if let Some(&indent) = self.indents.get(&first) {
            self.current = indent;
        }
    }

    /// Code that can have any indentation moves with the line of its condition.
    fn follow_moved_condition(&mut self, token: usize, check: &Check) {
        let opens = self.scope(token).opener == Some(token);
        let condition = self.last_condition(token);
        let Some(condition) = condition.or_else(|| self.scope(token).condition.filter(|_| opens))
        else {
            return;
        };
        let moved = self.moved(self.first_text(condition));
        if (moved < 0 && check.found > self.current) || (moved > 0 && check.found < self.current) {
            self.moved.insert(token, moved);
        }
    }

    fn ends_scope(&self, i: usize, starts_line: bool) -> bool {
        let is_open = self.open_scopes.iter().any(|&(close, _)| close == i);
        let opener = self.scope(i).opener.filter(|_| self.closes_scope(i));
        is_open || (starts_line && opener.is_some_and(|o| self.f.line(o) != self.f.line(i)))
    }

    fn close_scope(&mut self, close: usize, check: &mut Check) {
        self.open_scopes.pop();
        let Some(condition) = self.scope(close).condition else {
            return;
        };
        let first = self.first_line_of_string(self.first_code(condition));
        self.current = self.column(first);
        self.indents.insert(close, self.current);
        if self.f.is(close, b"}") {
            check.is_exact = true;
        } else {
            check.token = None;
        }
    }

    fn check_keyword(&mut self, token: usize, check: &mut Check) {
        let f = self.f;
        let code = self.codes[token];
        let scope = self.scope(token);
        if self.holds_indented_code(token) && scope.opener.is_some() {
            check.is_exact = self.last_bracket_end <= token
                || !self
                    .bracket_ends
                    .iter()
                    .any(|&end| end >= token && self.conditions(end) == self.conditions(token));
            if let Some(&(_, last)) = self.open_scopes.last()
                && self.scope(last).closer.is_some()
                && self.map.levels[last] == self.map.levels[token]
                && self.scope(last).closer == scope.closer
            {
                self.current -= self.options.indent;
                self.indents.insert(last, self.current);
            }
            if code == "closure" && check.found > self.current {
                check.expected = Some(self.options.round_up(check.found));
                check.is_exact = false;
            }
        }
        if self.is_method_modifier(token) || matches!(code, "else" | "close_tag") {
            check.is_exact = true;
        }
        match code {
            "open_tag" | "open_tag_with_echo" => {
                let column = f.column(token) as isize - 1;
                check.expected = Some(self.indent_in_html(token).unwrap_or(column));
            }
            "close_tag" => check.expected = Some(self.options.round_up(self.current)),
            "->" | "?->" => check.is_exact = false,
            _ => {}
        }
    }

    fn is_method_modifier(&self, i: usize) -> bool {
        const MODIFIERS: &[&[u8]] = &[
            b"private",
            b"public",
            b"protected",
            b"abstract",
            b"static",
            b"final",
        ];
        let f = self.f;
        if !f.is_any_keyword(i, MODIFIERS) || f.is(i + 1, b"::") {
            return false;
        }
        let next = f.next_effective(i + 1);
        if next.is_some_and(|next| matches!(self.codes[next], "closure" | "variable" | "fn")) {
            return false;
        }
        let paren = parens(f, i).next();
        let owner = paren.and_then(|open| paren_owner(f, &self.codes, open));
        owner.is_none_or(|owner| self.codes[owner] != "function")
    }

    /// The indentation of PHP that goes on in the same scope after HTML.
    fn indent_in_html(&self, open_tag: usize) -> Option<isize> {
        let f = self.f;
        let condition = self.last_condition(open_tag)?;
        let close_tag = f.prev(open_tag, |i| self.codes[i] == "close_tag")?;
        if self.conditions(open_tag) != self.conditions(close_tag) {
            return None;
        }
        let scope = self.scope(condition);
        let indent = self.indents.get(&scope.opener?).copied();
        indent.filter(|_| f.line(scope.closer.unwrap_or(0)) != f.line(open_tag))
    }

    fn indent(&self, i: usize, length: isize, change: isize) {
        let f = self.f;
        let padding = self.options.padding(length);
        if f.column(i) == 1 {
            f.replace(i, [&padding[..], ltrim(f.content(i))].concat());
        } else {
            f.replace(i - 1, padding);
        }
        if self.codes[i] != "doc_open" {
            return;
        }
        for line in self.rest_of_doc(i).filter(|&j| f.column(j) == 1) {
            let is_space = f.doc(line) == Some(DocPart::Space);
            let found = if is_space { f.length(line) as isize } else { 0 };
            f.replace(line, self.options.doc_padding(found + change));
        }
    }

    /// The tokens between the first and the last one of the doc comment.
    fn rest_of_doc(&self, open: usize) -> std::ops::Range<usize> {
        let close = self.f.next(open, |i| self.f.doc(i) == Some(DocPart::Close));
        open + 1..close.unwrap_or(open + 1)
    }

    /// Sets the indentation for what follows the token. Returns the last token
    /// to skip, or None to stop.
    fn enter(&mut self, i: usize, starts_line: bool) -> Option<usize> {
        let f = self.f;
        let scope = self.scope(i);
        let mut end = i;
        match self.codes[i] {
            "open_short_array" => {
                if let Some(close) = f.partner(i) {
                    self.note_bracket(close);
                }
            }
            "start_heredoc" => {
                end = f.next(i + 1, |j| self.codes[j] == "end_heredoc")?;
                let next = f.next_effective(end + 1);
                return Some(next.filter(|&next| f.is(next, b",")).unwrap_or(end));
            }
            "constant_string" | "double_quoted_string" => {
                let after = f.next(i + 1, |j| self.codes[j] != self.codes[i]);
                return Some(after.map_or(i, |after| after - 1));
            }
            "doc_open" => return Some(self.rest_of_doc(i).end),
            "open_tag" | "open_tag_with_echo" => {
                let column = if starts_line {
                    f.column(i) as isize - 1
                } else {
                    leading_space(f.content(self.first_text(i)))
                };
                self.last_open_tag = i;
                self.current = self.options.round_up(column + self.moved(i));
                self.indents.insert(i, self.current);
                return Some(i);
            }
            "close_tag" => {
                let mut column = 0;
                if f.line(self.last_open_tag) != f.line(i) {
                    column = f.column(i) as isize - 1;
                    self.last_close_tag = Some(i);
                } else if let Some(last) = self.last_close_tag {
                    column = f.column(last) as isize - 1;
                }
                self.current = self.options.round_up(column + self.moved(i));
                self.indents.insert(i, self.current);
                return Some(i);
            }
            "closure" | "anonymous_class" => {
                let (Some(open), Some(close)) = (scope.opener, scope.closer) else {
                    return Some(i);
                };
                if f.line(i) == f.line(close) {
                    return Some(close);
                }
                let first = self.first_line_of_string(self.first_text(i));
                self.current = self
                    .options
                    .round_down(self.column(first) + self.options.indent);
                self.open_scope(close, i);
                self.indents.insert(open, self.current);
                return Some(open);
            }
            _ => {}
        }
        let Some(condition) = scope.condition else {
            return Some(end);
        };
        if scope.opener == Some(i) {
            let close = scope.closer.unwrap_or(0);
            if f.line(i) == f.line(close) {
                return Some(close);
            }
            if self.holds_indented_code(condition) {
                self.current += self.options.indent;
                self.indents.insert(i, self.current);
                self.open_scope(close, condition);
                return Some(i);
            }
        }
        if scope.closer == Some(i)
            && matches!(
                self.codes[condition],
                "closure" | "anonymous_class" | "match" | "fn"
            )
        {
            self.leave_expression(i, condition);
        }
        Some(end)
    }

    fn open_scope(&mut self, close: usize, condition: usize) {
        match self.open_scopes.iter_mut().find(|(c, _)| *c == close) {
            Some(scope) => scope.1 = condition,
            None => self.open_scopes.push((close, condition)),
        }
    }

    /// Goes back to the indentation of the statement that the closure, class or
    /// match is in.
    fn leave_expression(&mut self, close: usize, owner: usize) {
        let f = self.f;
        let paren = f.scopes().paren(close).unwrap_or(0);
        let mut condition = self.last_condition(close).unwrap_or(0);
        let before = if paren > condition {
            condition = 0;
            f.prev_effective(paren)
        } else {
            Some(condition).filter(|&c| c > 0)
        };
        let before = before
            .or_else(|| prev_in_statement(f, owner, |i| matches!(self.codes[i], "=" | "return")));
        let mut first = self.first_text(before.unwrap_or(close));
        let start = self.statement_start(first, &[]);
        if start != first {
            first = self.first_text(start);
        }
        self.current = f.column(first) as isize - 1;
        if condition > 0 {
            self.current += self.options.indent;
        }
        let is_inner = |opener: Option<usize>| opener.is_none_or(|opener| opener < first);
        if self.closes_scope(first) && (condition == 0 || is_inner(self.scope(condition).opener)) {
            self.current = self.indents.get(&first).copied().unwrap_or(0);
        }
        self.current = self.options.round_up(self.current);
        self.indents.insert(first, self.current);
    }
}
