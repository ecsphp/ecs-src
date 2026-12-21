//! The alignment strategies of BinaryOperatorSpacesFixer, ported from blink.

use super::binary_operator_spaces::is_binary_operator;
use super::no_whitespace_before_comma_in_array::{Square, is_construct, square_kinds};
use crate::lexer::lex;
use crate::stream::Stream;
use crate::token::{Kind, Token};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Strategy {
    SingleSpace,
    AtLeastSingleSpace,
    NoSpace,
    Align,
    AlignByScope,
    AlignSingleSpace,
    AlignSingleSpaceByScope,
    AlignSingleSpaceMinimal,
    AlignSingleSpaceMinimalByScope,
}

impl Strategy {
    pub fn parse(v: &str) -> Option<Strategy> {
        Some(match v {
            "single_space" => Strategy::SingleSpace,
            "at_least_single_space" => Strategy::AtLeastSingleSpace,
            "no_space" => Strategy::NoSpace,
            "align" => Strategy::Align,
            "align_by_scope" => Strategy::AlignByScope,
            "align_single_space" => Strategy::AlignSingleSpace,
            "align_single_space_by_scope" => Strategy::AlignSingleSpaceByScope,
            "align_single_space_minimal" => Strategy::AlignSingleSpaceMinimal,
            "align_single_space_minimal_by_scope" => Strategy::AlignSingleSpaceMinimalByScope,
            _ => return None,
        })
    }

    fn is_single_space(self) -> bool {
        matches!(
            self,
            Strategy::AlignSingleSpace
                | Strategy::AlignSingleSpaceByScope
                | Strategy::AlignSingleSpaceMinimal
                | Strategy::AlignSingleSpaceMinimalByScope
        )
    }

    fn is_minimal(self) -> bool {
        matches!(
            self,
            Strategy::AlignSingleSpaceMinimal | Strategy::AlignSingleSpaceMinimalByScope
        )
    }

    fn is_by_scope(self) -> bool {
        matches!(
            self,
            Strategy::AlignByScope
                | Strategy::AlignSingleSpaceByScope
                | Strategy::AlignSingleSpaceMinimalByScope
        )
    }
}

/// SUPPORTED_OPERATORS: the operators "default" applies to.
pub const SUPPORTED: &[&str] = &[
    "=", "*", "/", "%", "<", ">", "|", "^", "+", "-", "&", "&=", "&&", "||", ".=", "/=", "=>",
    "==", ">=", "===", "!=", "<>", "!==", "<=", "and", "or", "xor", "-=", "%=", "*=", "|=", "+=",
    "<<", "<<=", ">>", ">>=", "^=", "**", "**=", "<=>", "??", "??=",
];

/// One run over a file with the operators of a configuration.
pub struct Run<'a> {
    pub operators: &'a [(String, Strategy)],
    align_operators: Vec<Vec<u8>>,
    align_strategy: Vec<Strategy>,
    deepest_level: usize,
    current_level: usize,
}

impl<'a> Run<'a> {
    pub fn new(operators: &'a [(String, Strategy)]) -> Self {
        Run {
            operators,
            align_operators: Vec::new(),
            align_strategy: Vec::new(),
            deepest_level: 0,
            current_level: 0,
        }
    }

    fn strategy(&self, op: &[u8]) -> Option<Strategy> {
        self.operators
            .iter()
            .find(|(o, _)| o.as_bytes() == op)
            .map(|(_, strategy)| *strategy)
    }

    /// applyFix: right to left, every binary operator is spaced or scheduled
    /// for alignment, then the scheduled operators are aligned.
    pub fn fix(&mut self, s: &mut Stream) -> bool {
        if self.operators.is_empty() {
            return false;
        }
        let mut changed = false;
        let mut index = s.len() as isize - 2;
        while index > 0 {
            let i = index as usize;
            if is_binary_operator(s, i) {
                if s.at(i).value == b"=" {
                    match declare_of_equal(s, i) {
                        Some(d) => index = d as isize,
                        None => changed |= self.fix_around(s, i),
                    }
                } else {
                    changed |= self.fix_around(s, i);
                }
                // the token before an operator is none
                index -= 1;
            }
            index -= 1;
        }
        s.clear_empty_tokens();
        if !self.align_operators.is_empty() {
            changed |= self.fix_alignment(s);
        }
        changed
    }

    /// fixWhiteSpaceAroundOperator
    fn fix_around(&mut self, s: &mut Stream, i: usize) -> bool {
        let op = s.at(i).value.to_ascii_lowercase();
        let Some(strategy) = self.strategy(&op) else {
            return false;
        };
        match strategy {
            Strategy::SingleSpace => return single_space(s, i),
            Strategy::AtLeastSingleSpace => {
                let mut changed = false;
                if !is_space(s, i + 1) {
                    s.insert_at(i + 1, space());
                    changed = true;
                }
                if !is_space(s, i - 1) {
                    s.insert_at(i, space());
                    changed = true;
                }
                return changed;
            }
            Strategy::NoSpace => {
                // cleared, so the indexes hold
                let mut changed = false;
                for (ws, neighbor) in [
                    (i + 1, next_non_space(s, i + 1)),
                    (i - 1, prev_non_space(s, i - 1)),
                ] {
                    if is_space(s, ws) {
                        let v = &s.at(ws).value;
                        if !v.is_empty() && !v.contains(&b'\n') && !is_comment_at(s, neighbor) {
                            s.set_value(ws, b"");
                            changed = true;
                        }
                    }
                }
                return changed;
            }
            _ => {}
        }
        match self.align_operators.iter().position(|o| *o == op) {
            Some(k) => self.align_strategy[k] = strategy,
            None => {
                self.align_operators.push(op);
                self.align_strategy.push(strategy);
            }
        }
        if matches!(strategy, Strategy::Align | Strategy::AlignByScope) {
            return false;
        }
        if is_space(s, i + 1) {
            if strategy.is_minimal() && s.at(i + 1).value != b" " {
                s.set_value(i + 1, b" ");
                return true;
            }
            return false;
        }
        s.insert_at(i + 1, space());
        true
    }

    /// fixAlignment: placeholders before the operators to align in a copy of
    /// the tokens, padded into columns line by line, then lexed again.
    fn fix_alignment(&mut self, s: &mut Stream) -> bool {
        self.deepest_level = 0;
        self.current_level = 0;
        let mut changed = false;
        for k in 0..self.align_operators.len() {
            let op = self.align_operators[k].clone();
            let strategy = self.align_strategy[k];
            let mut clone = Stream::new(s.tokens().to_vec());
            let squares = square_kinds(s);
            if op == b"=>" {
                self.inject_arrow(s, &mut clone, &squares, 0, s.len());
            } else {
                self.inject_default(s, &mut clone, &squares, 0, s.len(), &op);
            }
            // the operators with nothing to align with get their space too
            if strategy.is_single_space() {
                for index in (1..s.len().saturating_sub(1)).rev() {
                    let is_match = match op.as_slice() {
                        b"=>" => s.is_punct(Some(index), b"=>"),
                        b"=" => {
                            s.is_punct(Some(index), b"=")
                                && declare_of_equal(s, index).is_none()
                                && is_binary_operator(s, index)
                        }
                        _ => {
                            s.at(index).value.to_ascii_lowercase() == op
                                && is_binary_operator(s, index)
                        }
                    };
                    if is_match {
                        fix_space_before(&mut clone, index, strategy);
                    }
                }
            }
            let code = replace_placeholders(clone.render(), strategy, self.deepest_level);
            if code != s.render() {
                let n = s.len();
                s.replace_range(0, n - 1, lex(&code));
                changed = true;
            }
        }
        changed
    }

    /// injectAlignmentPlaceholdersDefault
    fn inject_default(
        &mut self,
        s: &Stream,
        clone: &mut Stream,
        squares: &[Square],
        start: usize,
        end: usize,
        op: &[u8],
    ) {
        let mut new_line = true;
        let mut index = start;
        while index < end {
            if clone.at(index).value.contains(&b'\n') {
                new_line = true;
            }
            let t = s.at(index);
            if new_line
                && t.value.to_ascii_lowercase() == op
                && is_binary_operator(s, index)
                && (t.value != b"=" || declare_of_equal(s, index).is_none())
            {
                let v = [placeholder(self.current_level).as_slice(), &t.value].concat();
                clone.set_value(index, v);
                new_line = false;
                index += 1;
                continue;
            }
            if s.is_keyword(Some(index), b"fn") {
                if let (Some(from), Some(until)) =
                    (s.next_meaningful(index), arrow_function_end(s, index))
                {
                    self.inject_nested_default(s, clone, squares, from + 1, until as isize - 1, op);
                    index = until;
                }
                index += 1;
                continue;
            }
            let mut at = index;
            if s.is_keyword(Some(index), b"function") || is_class_keyword(s, index) {
                let Some(next) = next_of_kind(s, index) else {
                    return;
                };
                index = next;
                // the default values of multi-line parameters are not aligned
                if s.is_punct(Some(index), b"(") {
                    if let Some(close) = s.match_forward(index) {
                        index = close;
                    }
                    index += 1;
                    continue;
                }
                if s.is_punct(Some(index), b";") {
                    index += 1;
                    continue;
                }
                at = index;
            }
            if s.kind(at) != Kind::Punct {
                index += 1;
                continue;
            }
            let v = s.at(at).value.as_slice();
            let nested = (v == b"{" && is_plain_brace(s, at))
                || (v == b"(" && !is_class_instantiation_paren(s, at))
                || (v == b"[" && squares[at] == Square::Array);
            let until = if nested {
                let Some(until) = s.match_forward(at) else {
                    index += 1;
                    continue;
                };
                self.inject_nested_default(s, clone, squares, at + 1, until as isize - 1, op);
                until
            } else if v == b"[" && squares[at] == Square::Index {
                let Some(until) = s.match_forward(at) else {
                    index += 1;
                    continue;
                };
                until
            } else {
                index += 1;
                continue;
            };
            index = until + 1;
        }
    }

    /// injectAlignmentPlaceholders: multi-line code at a new level.
    fn inject_nested_default(
        &mut self,
        s: &Stream,
        clone: &mut Stream,
        squares: &[Square],
        from: usize,
        until: isize,
        op: &[u8],
    ) {
        if is_multiline(clone, from, until) {
            self.deepest_level += 1;
            let current = self.current_level;
            self.current_level = self.deepest_level;
            self.inject_default(s, clone, squares, from, until.max(0) as usize, op);
            self.current_level = current;
        }
    }

    /// injectAlignmentPlaceholdersForArrow
    fn inject_arrow(
        &mut self,
        s: &Stream,
        clone: &mut Stream,
        squares: &[Square],
        start: usize,
        end: usize,
    ) {
        let mut new_line = true;
        let mut yield_found = false;
        let mut index = start;
        while index < end {
            if clone.at(index).value.contains(&b'\n') {
                new_line = true;
            }
            if s.is_keyword(Some(index), b"yield") {
                yield_found = true;
            }
            if s.is_keyword(Some(index), b"fn") {
                yield_found = false;
                if let (Some(from), Some(until)) =
                    (s.next_meaningful(index), arrow_function_end(s, index))
                {
                    self.inject_nested_arrow(s, clone, squares, from + 1, until as isize - 1);
                    index = until;
                }
                index += 1;
                continue;
            }
            // array( and [, not an index nor a destructuring
            if is_array_keyword(s, index)
                || (s.is_punct(Some(index), b"[") && squares[index] == Square::Array)
            {
                yield_found = false;
                let from = match s.kind(index) {
                    Kind::Keyword => s.next_meaningful(index),
                    _ => Some(index),
                };
                if let Some((from, until)) =
                    from.and_then(|from| Some((from, s.match_forward(from)?)))
                {
                    index = until;
                    self.inject_nested_arrow(s, clone, squares, from + 1, until as isize - 1);
                }
                index += 1;
                continue;
            }
            if s.kind(index) != Kind::Punct {
                index += 1;
                continue;
            }
            let v = s.at(index).value.to_vec();
            // there is no need to analyse the second arrow of a line
            if v == b"=>" && new_line {
                if yield_found {
                    self.deepest_level += 1;
                    self.current_level = self.deepest_level;
                }
                let mut content = [placeholder(self.current_level).as_slice(), &v].concat();
                if !is_space(clone, index + 1) {
                    content.push(b' ');
                } else if clone
                    .at(index + 1)
                    .value
                    .iter()
                    .all(|c| matches!(c, b' ' | b'\t'))
                {
                    clone.set_value(index + 1, b" ");
                }
                clone.set_value(index, content);
                new_line = false;
                yield_found = false;
                index += 1;
                continue;
            }
            match v.as_slice() {
                b";" => {
                    self.deepest_level += 1;
                    self.current_level += 1;
                }
                b"," => {
                    // to the end of the line, the next arrow or a multi-line array
                    let mut i = index;
                    while i + 1 < end {
                        if clone.at(i).value.contains(&b'\n') {
                            new_line = true;
                            break;
                        }
                        if s.is_punct(Some(i + 1), b"=>") {
                            break;
                        }
                        if is_array_keyword(s, i + 1)
                            || (s.is_punct(Some(i + 1), b"[") && squares[i + 1] == Square::Array)
                        {
                            let start = match is_array_keyword(s, i + 1) {
                                true => s.next_meaningful(i + 1),
                                false => Some(i + 1),
                            };
                            if let Some(start) = start
                                && let Some(close) = s.match_forward(start)
                                && is_multiline(clone, start, close as isize)
                            {
                                break;
                            }
                        }
                        index += 1;
                        i += 1;
                    }
                }
                b"{" | b"(" => {
                    let skip = (v == b"{" && !is_plain_brace(s, index))
                        || (v == b"(" && is_class_instantiation_paren(s, index));
                    if !skip && let Some(until) = s.match_forward(index) {
                        self.inject_nested_arrow(s, clone, squares, index + 1, until as isize - 1);
                        index = until;
                    }
                }
                _ => {}
            }
            index += 1;
        }
    }

    /// injectArrayAlignmentPlaceholders
    fn inject_nested_arrow(
        &mut self,
        s: &Stream,
        clone: &mut Stream,
        squares: &[Square],
        from: usize,
        until: isize,
    ) {
        if is_multiline(clone, from, until) {
            self.deepest_level += 1;
            let current = self.current_level;
            self.current_level = self.deepest_level;
            self.inject_arrow(s, clone, squares, from, until.max(0) as usize);
            self.current_level = current;
        }
    }
}

fn space() -> Token {
    Token::new(Kind::Whitespace, b" ")
}

fn is_space(s: &Stream, i: usize) -> bool {
    i < s.len() && s.kind(i) == Kind::Whitespace
}

fn is_comment_at(s: &Stream, i: Option<usize>) -> bool {
    i.is_some_and(|i| s.at(i).is_comment())
}

fn next_non_space(s: &Stream, i: usize) -> Option<usize> {
    s.next_non_whitespace(i)
}

fn prev_non_space(s: &Stream, i: usize) -> Option<usize> {
    s.prev_non_whitespace(i)
}

/// fixWhiteSpaceAroundOperatorToSingleSpace
fn single_space(s: &mut Stream, i: usize) -> bool {
    let mut changed = false;
    if is_space(s, i + 1) {
        let v = &s.at(i + 1).value;
        if v != b" " && !v.contains(&b'\n') && !is_comment_at(s, next_non_space(s, i + 1)) {
            s.set_value(i + 1, b" ");
            changed = true;
        }
    } else {
        s.insert_at(i + 1, space());
        changed = true;
    }
    if is_space(s, i - 1) {
        let v = &s.at(i - 1).value;
        if v != b" " && !v.contains(&b'\n') && !is_comment_at(s, prev_non_space(s, i - 1)) {
            s.set_value(i - 1, b" ");
            changed = true;
        }
    } else {
        s.insert_at(i, space());
        changed = true;
    }
    changed
}

/// fixWhiteSpaceBeforeOperator
fn fix_space_before(s: &mut Stream, i: usize, strategy: Strategy) {
    if !is_space(s, i - 1) {
        s.insert_at(i, space());
        return;
    }
    if !strategy.is_minimal() || is_comment_at(s, prev_non_space(s, i - 1)) {
        return;
    }
    let v = &s.at(i - 1).value;
    if v != b" " && !v.contains(&b'\n') {
        s.set_value(i - 1, b" ");
    }
}

fn is_t_string(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Ident && !is_construct(s, i)
}

/// isEqualPartOfDeclareStatement: the "declare" of "declare(name=".
pub fn declare_of_equal(s: &Stream, i: usize) -> Option<usize> {
    let name = s.prev_meaningful(i).filter(|&p| is_t_string(s, p))?;
    let open = s
        .prev_meaningful(name)
        .filter(|&p| s.is_punct(Some(p), b"("))?;
    s.prev_meaningful(open)
        .filter(|&p| s.is_keyword(Some(p), b"declare"))
}

/// A T_CLASS, not the name of a named argument.
fn is_class_keyword(s: &Stream, i: usize) -> bool {
    s.is_keyword(Some(i), b"class")
        && !s
            .next_meaningful(i)
            .is_some_and(|n| s.is_named_argument_colon(n))
}

fn is_array_keyword(s: &Stream, i: usize) -> bool {
    i < s.len() && s.is_keyword(Some(i), b"array") && s.is_punct(s.next_meaningful(i), b"(")
}

/// The last token of the arrow function at i.
fn arrow_function_end(s: &Stream, i: usize) -> Option<usize> {
    let mut index = (i + 1..s.len()).find(|&j| s.is_punct(Some(j), b"=>"))?;
    let last = || s.prev_meaningful(s.len());
    loop {
        let Some(next) = s.next_meaningful(index) else {
            return last();
        };
        index = next;
        match s.kind(index) {
            Kind::CloseTag | Kind::AttributeEnd => break,
            Kind::AttributeStart => match s.attribute_end(index) {
                Some(end) => index = end,
                None => return last(),
            },
            Kind::Punct => match s.at(index).value.as_slice() {
                b")" | b"]" | b"}" | b"," | b";" => return s.prev_meaningful(index),
                b"(" | b"[" | b"{" => match s.match_forward(index) {
                    Some(close) => index = close,
                    None => return last(),
                },
                _ => {}
            },
            _ => {}
        }
    }
    s.prev_meaningful(index)
}

/// getNextTokenOfKind($index, ['{', ';', '(']) with plain braces.
fn next_of_kind(s: &Stream, i: usize) -> Option<usize> {
    (i + 1..s.len()).find(|&j| {
        s.kind(j) == Kind::Punct
            && match s.at(j).value.as_slice() {
                b";" => true,
                b"{" => is_plain_brace(s, j),
                b"(" => !is_class_instantiation_paren(s, j),
                _ => false,
            }
    })
}

fn is_dynamic_brace_open(s: &Stream, open: usize) -> bool {
    if open > 0 && s.is_any_punct(Some(open - 1), &[b"->", b"?->"]) {
        return true;
    }
    s.prev_meaningful(open)
        .is_some_and(|p| s.at(p).is(Kind::Variable, b"$"))
}

/// The "{" at i stays a plain brace through BraceTransformer.
fn is_plain_brace(s: &Stream, i: usize) -> bool {
    if is_dynamic_brace_open(s, i) {
        return false;
    }
    let p = s.prev_meaningful(i);
    if s.is_punct(p, b"\\") {
        return false;
    }
    if s.is_punct(p, b"::")
        && let Some(end) = s.match_forward(i)
    {
        let n = s.next_meaningful(end);
        if s.is_any_punct(n, &[b";", b"::"]) || n.is_some_and(|n| s.kind(n) == Kind::CloseTag) {
            return false;
        }
    }
    !is_property_hook_brace(s, i)
}

/// transformIntoPropertyHookBraces
fn is_property_hook_brace(s: &Stream, i: usize) -> bool {
    let mut n = s.next_meaningful(i);
    while let Some(a) = n.filter(|&a| s.kind(a) == Kind::AttributeStart) {
        n = s.attribute_end(a).and_then(|end| s.next_meaningful(end));
    }
    let Some(n) = n.filter(|&n| s.kind(n) == Kind::Ident) else {
        return false;
    };
    let name = s.at(n).value.to_ascii_lowercase();
    if name != b"get" && name != b"set" {
        return false;
    }
    let nn = s.next_meaningful(n);
    if s.is_any_punct(nn, &[b"{", b";", b"=>"]) {
        return true;
    }
    if s.is_punct(nn, b"(")
        && let Some(end) = nn.and_then(|nn| s.match_forward(nn))
    {
        return s.is_any_punct(s.next_meaningful(end), &[b"{", b"=>"]);
    }
    false
}

/// BraceClassInstantiationTransformer: the "(" of "(new Foo)".
fn is_class_instantiation_paren(s: &Stream, i: usize) -> bool {
    if !s.is_punct(Some(i), b"(") || !s.is_keyword(s.next_meaningful(i), b"new") {
        return false;
    }
    let Some(p) = s.prev_meaningful(i) else {
        return true;
    };
    match s.kind(p) {
        Kind::Punct => !s.is_any_punct(Some(p), &[b")", b"]"]),
        Kind::Variable => false,
        Kind::Ident => !is_t_string(s, p),
        Kind::Keyword => !s.is_any_keyword(
            Some(p),
            &[
                b"array", b"class", b"elseif", b"for", b"foreach", b"if", b"static", b"switch",
                b"while",
            ],
        ),
        _ => true,
    }
}

/// Tokens::isPartialCodeMultiline over [start, end].
fn is_multiline(s: &Stream, start: usize, end: isize) -> bool {
    if end < 0 {
        return false;
    }
    let end = (end as usize).min(s.len().saturating_sub(1));
    (start..=end).any(|i| s.at(i).value.contains(&b'\n'))
}

fn placeholder(level: usize) -> Vec<u8> {
    format!("\x02 ALIGNABLE{level} \x03").into_bytes()
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn replace_all(haystack: &[u8], needle: &[u8], with: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(haystack.len());
    let mut i = 0;
    while i < haystack.len() {
        if haystack[i..].starts_with(needle) {
            out.extend_from_slice(with);
            i += needle.len();
        } else {
            out.push(haystack[i]);
            i += 1;
        }
    }
    out
}

/// replacePlaceholders: level by level, the placeholders of consecutive
/// lines (of the whole level for the by_scope strategies) are padded to the
/// rightmost one, then removed.
fn replace_placeholders(mut code: Vec<u8>, strategy: Strategy, deepest_level: usize) -> Vec<u8> {
    for j in 0..=deepest_level {
        let placeholder = placeholder(j);
        if find(&code, &placeholder).is_none() {
            continue;
        }
        let mut lines: Vec<Vec<u8>> = code.split(|&c| c == b'\n').map(<[u8]>::to_vec).collect();
        let mut groups: Vec<Vec<usize>> = vec![Vec::new()];
        for (index, line) in lines.iter().enumerate() {
            if find(line, &placeholder).is_some() {
                groups.last_mut().unwrap().push(index);
            } else if !strategy.is_by_scope() {
                groups.push(Vec::new());
            }
        }
        for group in groups.iter().filter(|g| !g.is_empty()) {
            if strategy != Strategy::Align {
                for &index in group {
                    let line = &lines[index];
                    let pos = find(line, &placeholder).unwrap();
                    let mut before = line[..pos].to_vec();
                    if matches!(
                        strategy,
                        Strategy::AlignSingleSpace | Strategy::AlignSingleSpaceByScope
                    ) {
                        if !before.ends_with(b" ") {
                            before.push(b' ');
                        }
                    } else if strategy.is_minimal() && !is_horizontal_space(&before) {
                        // an indentation stays, for another fixer
                        while before
                            .last()
                            .is_some_and(|c| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0 | 0x0B))
                        {
                            before.pop();
                        }
                        before.push(b' ');
                    }
                    before.extend_from_slice(&line[pos..]);
                    lines[index] = before;
                }
            }
            let width = |line: &[u8]| str_width(&line[..find(line, &placeholder).unwrap()]);
            let rightmost = group.iter().map(|&i| width(&lines[i])).max().unwrap_or(0);
            for &index in group {
                let delta = rightmost - width(&lines[index]);
                if delta > 0 {
                    let padded = [vec![b' '; delta], placeholder.clone()].concat();
                    lines[index] = replace_all(&lines[index], &placeholder, &padded);
                }
            }
        }
        code = replace_all(&lines.join(&b'\n'), &placeholder, b"");
    }
    code
}

/// Decodes the character at the start of v as Go's utf8.DecodeRune does:
/// an invalid byte is one character.
fn decode(v: &[u8]) -> (Option<char>, usize) {
    let len = match v[0] {
        0x00..=0x7F => 1,
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => return (None, 1),
    };
    match v.get(..len).and_then(|c| std::str::from_utf8(c).ok()) {
        Some(c) => (c.chars().next(), len),
        None => (None, 1),
    }
}

/// Preg::match('/^\h+$/u') on valid UTF-8, else without the u modifier.
fn is_horizontal_space(v: &[u8]) -> bool {
    if v.is_empty() {
        return false;
    }
    match std::str::from_utf8(v) {
        Err(_) => v.iter().all(|c| matches!(c, b' ' | b'\t' | 0xA0)),
        Ok(text) => text.chars().all(|r| {
            matches!(
                r as u32,
                0x20 | 0x09 | 0xA0 | 0x1680 | 0x180E | 0x2000..=0x200A | 0x202F | 0x205F | 0x3000
            )
        }),
    }
}

/// mb_strwidth
fn str_width(mut v: &[u8]) -> usize {
    let mut width = 0;
    while !v.is_empty() {
        let (c, size) = decode(v);
        v = &v[size..];
        width += 1;
        if size > 1 && c.is_some_and(is_wide) {
            width += 1;
        }
    }
    width
}

fn is_wide(c: char) -> bool {
    let c = c as u32;
    WIDE.binary_search_by(|&(lo, hi)| {
        if c < lo {
            std::cmp::Ordering::Greater
        } else if c > hi {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Equal
        }
    })
    .is_ok()
}

/// The code points mb_strwidth counts as two columns.
const WIDE: &[(u32, u32)] = &[
    (0x1100, 0x115F),
    (0x231A, 0x231B),
    (0x2329, 0x232A),
    (0x23E9, 0x23EC),
    (0x23F0, 0x23F0),
    (0x23F3, 0x23F3),
    (0x25FD, 0x25FE),
    (0x2614, 0x2615),
    (0x2630, 0x2637),
    (0x2648, 0x2653),
    (0x267F, 0x267F),
    (0x268A, 0x268F),
    (0x2693, 0x2693),
    (0x26A1, 0x26A1),
    (0x26AA, 0x26AB),
    (0x26BD, 0x26BE),
    (0x26C4, 0x26C5),
    (0x26CE, 0x26CE),
    (0x26D4, 0x26D4),
    (0x26EA, 0x26EA),
    (0x26F2, 0x26F3),
    (0x26F5, 0x26F5),
    (0x26FA, 0x26FA),
    (0x26FD, 0x26FD),
    (0x2705, 0x2705),
    (0x270A, 0x270B),
    (0x2728, 0x2728),
    (0x274C, 0x274C),
    (0x274E, 0x274E),
    (0x2753, 0x2755),
    (0x2757, 0x2757),
    (0x2795, 0x2797),
    (0x27B0, 0x27B0),
    (0x27BF, 0x27BF),
    (0x2B1B, 0x2B1C),
    (0x2B50, 0x2B50),
    (0x2B55, 0x2B55),
    (0x2E80, 0x2E99),
    (0x2E9B, 0x2EF3),
    (0x2F00, 0x2FD5),
    (0x2FF0, 0x303E),
    (0x3041, 0x3096),
    (0x3099, 0x30FF),
    (0x3105, 0x312F),
    (0x3131, 0x318E),
    (0x3190, 0x31E5),
    (0x31EF, 0x321E),
    (0x3220, 0x3247),
    (0x3250, 0xA48C),
    (0xA490, 0xA4C6),
    (0xA960, 0xA97C),
    (0xAC00, 0xD7A3),
    (0xF900, 0xFAFF),
    (0xFE10, 0xFE19),
    (0xFE30, 0xFE52),
    (0xFE54, 0xFE66),
    (0xFE68, 0xFE6B),
    (0xFF01, 0xFF60),
    (0xFFE0, 0xFFE6),
    (0x16FE0, 0x16FE4),
    (0x16FF0, 0x16FF6),
    (0x17000, 0x18CD5),
    (0x18CFF, 0x18D1E),
    (0x18D80, 0x18DF2),
    (0x1AFF0, 0x1AFF3),
    (0x1AFF5, 0x1AFFB),
    (0x1AFFD, 0x1AFFE),
    (0x1B000, 0x1B122),
    (0x1B132, 0x1B132),
    (0x1B150, 0x1B152),
    (0x1B155, 0x1B155),
    (0x1B164, 0x1B167),
    (0x1B170, 0x1B2FB),
    (0x1D300, 0x1D356),
    (0x1D360, 0x1D376),
    (0x1F004, 0x1F004),
    (0x1F0CF, 0x1F0CF),
    (0x1F18E, 0x1F18E),
    (0x1F191, 0x1F19A),
    (0x1F200, 0x1F202),
    (0x1F210, 0x1F23B),
    (0x1F240, 0x1F248),
    (0x1F250, 0x1F251),
    (0x1F260, 0x1F265),
    (0x1F300, 0x1F320),
    (0x1F32D, 0x1F335),
    (0x1F337, 0x1F37C),
    (0x1F37E, 0x1F393),
    (0x1F3A0, 0x1F3CA),
    (0x1F3CF, 0x1F3D3),
    (0x1F3E0, 0x1F3F0),
    (0x1F3F4, 0x1F3F4),
    (0x1F3F8, 0x1F43E),
    (0x1F440, 0x1F440),
    (0x1F442, 0x1F4FC),
    (0x1F4FF, 0x1F53D),
    (0x1F54B, 0x1F54E),
    (0x1F550, 0x1F567),
    (0x1F57A, 0x1F57A),
    (0x1F595, 0x1F596),
    (0x1F5A4, 0x1F5A4),
    (0x1F5FB, 0x1F64F),
    (0x1F680, 0x1F6C5),
    (0x1F6CC, 0x1F6CC),
    (0x1F6D0, 0x1F6D2),
    (0x1F6D5, 0x1F6D8),
    (0x1F6DC, 0x1F6DF),
    (0x1F6EB, 0x1F6EC),
    (0x1F6F4, 0x1F6FC),
    (0x1F7E0, 0x1F7EB),
    (0x1F7F0, 0x1F7F0),
    (0x1F90C, 0x1F93A),
    (0x1F93C, 0x1F945),
    (0x1F947, 0x1F9FF),
    (0x1FA70, 0x1FA7C),
    (0x1FA80, 0x1FA8A),
    (0x1FA8E, 0x1FAC6),
    (0x1FAC8, 0x1FAC8),
    (0x1FACD, 0x1FADC),
    (0x1FADF, 0x1FAEA),
    (0x1FAEF, 0x1FAF8),
    (0x20000, 0x2FFFD),
    (0x30000, 0x3FFFD),
];
