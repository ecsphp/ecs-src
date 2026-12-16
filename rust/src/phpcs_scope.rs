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
];

/// Every punctuation that the scope map looks at.
const PUNCTUATION: &[Code] = &[
    "(", ")", ";", "->", ",", "{", "}", ":", "=", "=>", "$", "?->", "&=", "|=", ".=", "/=", "-=",
    "**=", "%=", "*=", "+=", "^=", "<<=", ">>=", "??=",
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
    )
}

/// A "{" after this belongs to an expression.
fn continues_in_brace(code: Code) -> bool {
    matches!(code, "$" | "variable" | "->" | "?->" | "," | "(" | "=>") || code.ends_with('=')
}

impl PhpcsScopes {
    pub fn new(file: &PhpcsFile) -> Self {
        let len = file.toks.len();
        let mut map = PhpcsScopes {
            codes: codes(file),
            scopes: vec![Scope::default(); len],
            paren_closers: vec![None; len],
            paren_owners: vec![None; len],
            parens: vec![None; len],
        };
        map.mark_inline_elses(file);
        map.map_parens(file);
        let mut i = 0;
        while i < len {
            if opener(map.codes[i]).is_some() && map.scopes[i].condition.is_none() {
                i = map.map_scope(file, i, 1, &mut 0);
            }
            i += 1;
        }
        map.fix_cases(file);
        map
    }

    /// Retags the ":" of a ternary.
    fn mark_inline_elses(&mut self, file: &PhpcsFile) {
        let mut ternaries = Vec::new();
        for (i, code) in self.codes.iter_mut().enumerate() {
            if file.is(i, b"?") && is_inline_then(file, i) {
                ternaries.push(i);
            } else if file.is(i, b":")
                && let Some(&then) = ternaries.last()
                && is_inline_else(file, i, then)
            {
                ternaries.pop();
                *code = "inline_else";
            }
        }
    }

    fn map_parens(&mut self, file: &PhpcsFile) {
        let mut stack: Vec<usize> = Vec::new();
        for (i, t) in file.toks.iter().enumerate() {
            if file.is(i, b")") && stack.last().is_some_and(|&open| t.closer == Some(open)) {
                stack.pop();
            }
            self.parens[i] = stack.last().copied();
            if file.is(i, b"(") && t.closer.is_some() {
                stack.push(i);
            }
            let code = self.codes[i];
            if !has_parens(code) {
                continue;
            }
            let is_name = |j| code == "function" && (self.codes[j] == "string" || file.is(j, b"&"));
            let open = (i + 1..file.toks.len()).find(|&j| !file.is_empty(j) && !is_name(j));
            if let Some(open) = open.filter(|&j| file.is(j, b"("))
                && let Some(close) = file.toks[open].closer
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
        file: &PhpcsFile,
        start: usize,
        mut depth: usize,
        ignore: &mut usize,
    ) -> usize {
        let code = self.codes[start];
        let Some(current) = opener(code) else {
            return start;
        };
        let mut open = current.start.contains(&code).then_some(start);
        let mut start_line = file.toks[start].line;
        let original_ignore = *ignore;
        let mut i = start;
        loop {
            i += 1;
            if i >= file.toks.len() {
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
                        i = self.map_scope(file, i, depth + 1, ignore);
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
                            None => self.map_scope(file, i, depth + 1, ignore),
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
                    return file.toks.len();
                }
                i = self.map_scope(file, i, depth + 1, ignore);
                depth = old_depth;
                if has_braces {
                    *ignore = old_ignore;
                }
            }
            if current.start.contains(&token) && open.is_none() {
                if token == "{" {
                    let in_parens = self.paren_closers[start].is_some_and(|close| i < close);
                    let before = file.prev_effective(i).unwrap_or(0);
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
                    && let Some(close) = file.toks[i].closer
                {
                    start_line = file.toks[close].line;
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
            } else if file.toks.get(i).is_some_and(|t| t.line >= start_line + 30)
                && !matches!(self.codes[i - 1], "whitespace" | "comment")
                && !current.strict
            {
                return start;
            }
        }
    }

    /// The backward pass of PHP::processAdditional: a "case" whose body is a
    /// braced block gets that block as its scope.
    fn fix_cases(&mut self, file: &PhpcsFile) {
        for i in (0..file.toks.len()).rev() {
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
            let Some(first) = file.next_effective(open) else {
                continue;
            };
            if matches!(self.codes[first], "case" | "default") {
                self.scopes[i].closer = self.scopes[first].closer;
                continue;
            }
            let (Some(close), Some(new_close)) = (closer, file.toks[first].closer) else {
                continue;
            };
            if self.codes[first] != "{" || self.scopes[first].condition.is_some() {
                continue;
            }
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

    /// Gives the token that ends each arrow function to its "fn", as
    /// PHP::processAdditional does.
    pub fn map_arrow_functions(&mut self, file: &PhpcsFile) {
        for i in (0..file.toks.len()).rev() {
            if file.is_keyword(i, b"fn")
                && let Some(end) = arrow_function_end(file, i)
            {
                self.scopes[end].condition = Some(i);
            }
        }
    }
}

fn codes(file: &PhpcsFile) -> Vec<Code> {
    let has_enum = (0..file.toks.len()).any(|i| file.is_keyword(i, b"enum"));
    let mut codes: Vec<Code> = Vec::with_capacity(file.toks.len());
    let mut in_use_group = false;
    for i in 0..file.toks.len() {
        let mut code = code(file, &codes, i, has_enum);
        match code {
            "open_use_group" => in_use_group = true,
            "close_use_group" => in_use_group = false,
            // "use function" imports a function
            "function" | "const" => {
                let before = file.prev_effective(i);
                if in_use_group || before.is_some_and(|p| file.is_keyword(p, b"use")) {
                    code = "string";
                }
            }
            _ => {}
        }
        codes.push(code);
    }
    codes
}

fn code(file: &PhpcsFile, codes: &[Code], i: usize, has_enum: bool) -> Code {
    let t = &file.toks[i];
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
            let opens_group = |p: usize| file.toks[p].orig.ends_with(b"\\");
            if *t.orig == *b"{"
                && t.closer.is_some()
                && file.prev_effective(i).is_some_and(opens_group)
            {
                return "open_use_group";
            }
            if *t.orig == *b"}" && t.closer.is_some_and(|open| codes[open] == "open_use_group") {
                return "close_use_group";
            }
            known(PUNCTUATION, &t.orig)
        }
        Kind::String if t.heredoc => {
            let is_heredoc = |j: usize| file.toks.get(j).is_some_and(|t| t.heredoc);
            if i == 0 || !is_heredoc(i - 1) {
                "start_heredoc"
            } else if !is_heredoc(i + 1) {
                "end_heredoc"
            } else {
                "other"
            }
        }
        Kind::Ident => {
            let name = t.orig.strip_prefix(b"\\").unwrap_or(&t.orig);
            let is_exit = name.eq_ignore_ascii_case(b"exit") || name.eq_ignore_ascii_case(b"die");
            let is_member = |p: usize| {
                file.is(p, b"->")
                    || file.is(p, b"?->")
                    || file.is(p, b"::")
                    || file.is_keyword(p, b"function")
            };
            if is_exit && !file.prev_effective(i).is_some_and(is_member) {
                return "exit";
            }
            "string"
        }
        Kind::Keyword => match known(KEYWORDS, &t.orig.to_ascii_lowercase()) {
            "default" if is_match_default(file, i) => "match_default",
            "case" if has_enum && is_enum_case(file, i) => "enum_case",
            code => code,
        },
        _ => "other",
    }
}

fn is_match_default(file: &PhpcsFile, i: usize) -> bool {
    (i + 1..file.toks.len())
        .find(|&j| !file.is_empty(j) && !file.is(j, b","))
        .is_some_and(|j| file.is(j, b"=>"))
}

fn is_enum_case(file: &PhpcsFile, i: usize) -> bool {
    let is_body = |j: usize| {
        file.is(j, b"{")
            && file.toks[j].closer.is_some_and(|close| close > i)
            && closes_scope(file, j)
    };
    (0..i)
        .rev()
        .find(|&j| is_body(j))
        .and_then(|open| brace_owner(file, open))
        .is_some_and(|owner| file.is_keyword(owner, b"enum"))
}

/// The "{" starts a body, not a dynamic name.
fn closes_scope(file: &PhpcsFile, open: usize) -> bool {
    file.prev_effective(open).is_none_or(|p| {
        let is_access = [&b"->"[..], b"?->", b"::", b"$"]
            .iter()
            .any(|v| file.is(p, v));
        file.toks[p].kind != Kind::Variable && !is_access
    })
}

const BRACE_OWNERS: &[&[u8]] = &[
    b"function",
    b"class",
    b"interface",
    b"trait",
    b"enum",
    b"match",
    b"switch",
    b"if",
    b"elseif",
    b"else",
    b"for",
    b"foreach",
    b"while",
    b"do",
    b"try",
    b"catch",
    b"finally",
    b"declare",
    b"namespace",
];

/// The keyword that a "{" belongs to.
fn brace_owner(file: &PhpcsFile, open: usize) -> Option<usize> {
    let mut j = open;
    while j > 0 {
        j -= 1;
        let t = &file.toks[j];
        match t.kind {
            Kind::Variable => return None,
            Kind::Punct => match &*t.orig {
                b")" | b"]" => j = t.closer.unwrap_or(j),
                b";" | b"{" | b"}" | b"(" | b"[" | b"->" | b"?->" | b"::" | b"=" => return None,
                _ => {}
            },
            Kind::Keyword if BRACE_OWNERS.iter().any(|v| t.orig.eq_ignore_ascii_case(v)) => {
                return Some(j);
            }
            _ => {}
        }
    }
    None
}

fn is_inline_then(file: &PhpcsFile, i: usize) -> bool {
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
    let mut is_named = false;
    for j in i + 1..file.toks.len() {
        if file.is_empty(j) {
            continue;
        }
        let t = &file.toks[j];
        if (t.kind == Kind::Ident && !is_magic(&t.orig))
            || file.is_keyword(j, b"array")
            || file.is_keyword(j, b"namespace")
            || file.is(j, b"\\")
        {
            is_named = true;
            continue;
        }
        if !is_named {
            return !file.is_keyword(j, b"callable");
        }
        return file.is(j, b"::") || file.is(j, b"(") || file.is(j, b":");
    }
    false
}

fn is_inline_else(file: &PhpcsFile, i: usize, then: usize) -> bool {
    if let Some(p) = file.prev_effective(i) {
        // a named argument
        if file.toks[p].kind == Kind::Ident
            && file
                .prev_effective(p)
                .is_some_and(|pp| file.is(pp, b"(") || file.is(pp, b","))
        {
            return false;
        }
        // a return type
        if file.is(p, b")")
            && let Some(open) = file.toks[p].closer
        {
            let owner = (1..open)
                .rev()
                .find(|&j| !file.is_empty(j) && file.toks[j].kind != Kind::Ident)
                .unwrap_or(0);
            if file.is_keyword(owner, b"function")
                || file.is_keyword(owner, b"fn")
                || file.is_keyword(owner, b"use")
            {
                return false;
            }
        }
    }
    for j in (then + 1..=i).rev() {
        if file.is_keyword(j, b"case") || file.is_keyword(j, b"default") {
            return false;
        }
        if file.is(j, b";") || file.is(j, b"{") || file.is(j, b"}") {
            break;
        }
    }
    true
}

/// The token that ends the expression of the arrow function at i.
fn arrow_function_end(file: &PhpcsFile, i: usize) -> Option<usize> {
    let mut arrow = i + 1;
    while !file.is(arrow, b"=>") {
        if arrow >= file.toks.len() || file.is(arrow, b";") || file.is(arrow, b"{") {
            return None;
        }
        if file.is(arrow, b"(") {
            arrow = file.toks[arrow].closer.unwrap_or(arrow);
        }
        arrow += 1;
    }
    let last_in = |end: usize| {
        file.prev_effective(end)
            .filter(|&j| j > arrow)
            .unwrap_or(end)
    };
    let mut last_end = None;
    let mut in_ternary = false;
    let mut j = arrow;
    loop {
        j += 1;
        let t = file.toks.get(j)?;
        if file.is(j, b"}")
            && let Some(open) = t.closer
            && let Some(owner) = brace_owner(file, open)
            && file.is_keyword(owner, b"match")
        {
            if arrow < owner {
                continue;
            }
            return last_end.or(Some(last_in(j)));
        }
        if file.is(j, b":") && in_ternary {
            in_ternary = false;
            continue;
        }
        let ends = matches!(t.kind, Kind::OpenTag | Kind::CloseTag)
            || [&b":"[..], b",", b";", b")", b"]", b"}"]
                .iter()
                .any(|v| file.is(j, v));
        if ends {
            if last_end.is_some() && t.closer.is_some_and(|open| open < arrow) {
                return Some(last_in(j));
            }
            return Some(j);
        }
        if !file.is_keyword(j, b"fn")
            && let Some(close) = scope_closer(file, j)
        {
            j = close - 1;
            continue;
        }
        if (file.is(j, b"(") || file.is(j, b"[") || file.is(j, b"{"))
            && let Some(close) = t.closer
        {
            j = close;
            last_end = Some(j);
            continue;
        }
        if (file.is_keyword(j, b"array") || file.is_keyword(j, b"list"))
            && let Some(open) = file.next_effective(j).filter(|&o| file.is(o, b"("))
            && let Some(close) = file.toks[open].closer
        {
            j = close;
            last_end = Some(j);
            continue;
        }
        if file.is(j, b"?") {
            in_ternary = true;
        }
    }
}

/// The "}" of the body that the token at i, its "{" or its keyword, opens.
fn scope_closer(file: &PhpcsFile, i: usize) -> Option<usize> {
    if file.is(i, b"{") {
        return file.toks[i].closer.filter(|_| closes_scope(file, i));
    }
    let is_owner = BRACE_OWNERS
        .iter()
        .any(|v| *v != b"namespace" && file.is_keyword(i, v));
    if !is_owner {
        return None;
    }
    let mut j = i + 1;
    while j < file.toks.len() {
        if file.is(j, b"(") || file.is(j, b"[") {
            j = file.toks[j].closer?;
        } else if file.is(j, b"{") {
            return file.toks[j].closer;
        } else if file.is(j, b";")
            || (file.is(j, b":")
                && !file.is_keyword(i, b"function")
                && !file.is_keyword(i, b"enum"))
        {
            return None;
        }
        j += 1;
    }
    None
}
