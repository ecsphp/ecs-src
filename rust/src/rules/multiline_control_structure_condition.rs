use crate::array_items::ensure_whitespace;
use crate::conditions::is_assignment;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::statements::{block_end, condition, is_ternary_mark, with_joined_space};
use crate::stream::Stream;
use crate::token::{Kind, Part};

const CONTROL_STRUCTURES: &[&str] = &["do_while", "elseif", "if", "while"];

/// Puts each predicate of a condition on its own line: "if ($a && $b) {" gets
/// a line for "$a" and one for "&& $b".
#[derive(Clone)]
pub struct MultilineControlStructureCondition {
    pub control_structures: Vec<String>,
    pub minimum_predicates: usize,
}

impl Default for MultilineControlStructureCondition {
    fn default() -> Self {
        Self {
            control_structures: CONTROL_STRUCTURES.iter().map(|&n| n.into()).collect(),
            minimum_predicates: 2,
        }
    }
}

impl Fixer for MultilineControlStructureCondition {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ControlStructure\MultilineControlStructureConditionFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ControlStructure/MultilineControlStructureConditionFixer.php")
    }

    fn priority(&self) -> i32 {
        1
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(names) = options
            .get("control_structures")
            .and_then(Value::as_strings)
        {
            f.control_structures = names.into_iter().map(String::from).collect();
        }
        if let Some(minimum) = options.get("minimum_predicates") {
            match minimum.as_i64().and_then(|n| usize::try_from(n).ok()) {
                Some(n) if n >= 2 => f.minimum_predicates = n,
                _ => options.refuse("minimum_predicates"),
            }
        }
        Some(Box::new(f))
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        (0..s.len()).any(|i| s.is_any_keyword(Some(i), &[b"if", b"elseif", b"while"]))
            && (0..s.len()).any(|i| is_boolean_operator(s, i))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let mut changed = false;
            for i in (0..s.len()).rev() {
                let is_enabled = control_structure(s, i)
                    .is_some_and(|name| self.control_structures.iter().any(|n| n == name));
                if is_enabled && let Some((open, close)) = condition(s, i) {
                    changed |= self.fix_condition(s, i, open, close);
                }
            }
            changed
        })
    }
}

impl MultilineControlStructureCondition {
    fn fix_condition(&self, s: &mut Stream, keyword: usize, open: usize, close: usize) -> bool {
        let Some(operators) = operators(s, open, close) else {
            return false;
        };
        if operators.len() + 1 < self.minimum_predicates {
            return false;
        }
        let Some(existing) = existing_indent(s, keyword) else {
            return false;
        };
        let indent = [existing.as_slice(), s.indent().as_bytes()].concat();
        let line = [b"\n", indent.as_slice()].concat();

        let mut changed = false;
        let mut previous = open;
        for &boundary in operators.iter().chain([&close]) {
            if let (Some(start), Some(end)) =
                (s.next_meaningful(previous), s.prev_meaningful(boundary))
            {
                changed |= reindent_predicate(s, start, end, &indent);
            }
            previous = boundary;
        }

        changed |= ensure_whitespace(s, close - 1, 1, &[b"\n", existing.as_slice()].concat());
        for &i in operators.iter().rev() {
            if is_newline(s, i + 1) && !is_newline(s, i - 1) {
                changed |= ensure_whitespace(s, i + 1, 0, &line);
                continue;
            }
            if is_newline(s, i + 1) || s.kind(i + 1) != Kind::Whitespace {
                changed |= ensure_whitespace(s, i + 1, 0, b" ");
            }
            changed |= ensure_whitespace(s, i - 1, 1, &line);
        }
        changed | ensure_whitespace(s, open + 1, 0, &line)
    }
}

/// The name in the control_structures option of the keyword at i.
fn control_structure(s: &Stream, i: usize) -> Option<&'static str> {
    if s.is_keyword(Some(i), b"if") {
        let after_else = s.is_keyword(s.prev_meaningful(i), b"else");
        return Some(if after_else { "elseif" } else { "if" });
    }
    if s.is_keyword(Some(i), b"elseif") {
        return Some("elseif");
    }
    if !s.is_keyword(Some(i), b"while") {
        return None;
    }
    Some(if s.do_of_while(i).is_some() {
        "do_while"
    } else {
        "while"
    })
}

fn is_symbolic_operator(s: &Stream, i: usize) -> bool {
    s.is_any_punct(Some(i), &[b"&&", b"||"])
}

fn is_boolean_operator(s: &Stream, i: usize) -> bool {
    is_symbolic_operator(s, i) || s.is_any_keyword(Some(i), &[b"and", b"or", b"xor"])
}

/// Takes everything to its right as its operand, also "and", "or" and "xor".
fn swallows_operands(s: &Stream, i: usize) -> bool {
    const NAMES: &[&[u8]] = &[
        b"fn",
        b"include",
        b"include_once",
        b"require",
        b"require_once",
        b"throw",
    ];
    s.is_any_keyword(Some(i), NAMES)
}

/// Binds less tightly than "&&" and "||".
fn is_looser_operator(s: &Stream, i: usize) -> bool {
    let t = s.at(i);
    // the lexer makes one token of "yield from"
    let is_yield = || {
        t.kind == Kind::Keyword
            && t.value
                .get(..5)
                .is_some_and(|v| v.eq_ignore_ascii_case(b"yield"))
    };
    is_assignment(t)
        || s.is_punct(Some(i), b"??")
        || is_ternary_mark(s, i)
        || s.is_keyword(Some(i), b"print")
        || is_yield()
}

/// The boolean operators between the predicates, None when a line break before
/// them would be misleading or there is a comment.
fn operators(s: &Stream, open: usize, close: usize) -> Option<Vec<usize>> {
    if s.has_comment(open, close) {
        return None;
    }
    let mut operators = Vec::new();
    let (mut has_symbolic, mut has_looser) = (false, false);
    let mut string_depth = 0;
    let mut i = open;
    while i + 1 < close {
        i += 1;
        let t = s.at(i);
        if t.kind == Kind::String {
            match t.part {
                Part::Head => string_depth += 1,
                Part::Tail => string_depth -= 1,
                _ => {}
            }
        }
        if string_depth > 0 {
            continue;
        }
        if swallows_operands(s, i) {
            return None;
        }
        if let Some(end) = block_end(s, i) {
            i = end;
        } else if is_boolean_operator(s, i) {
            operators.push(i);
            has_symbolic |= is_symbolic_operator(s, i);
        } else {
            has_looser |= is_looser_operator(s, i);
        }
    }
    (!(has_symbolic && has_looser)).then_some(operators)
}

/// The indent of the line of the control structure at i, None when there is more
/// before it than "}", "else" or the open tag.
fn existing_indent(s: &Stream, i: usize) -> Option<Vec<u8>> {
    for j in (0..i).rev() {
        let t = s.at(j);
        if t.kind == Kind::Whitespace {
            if t.value.contains(&b'\n') {
                break;
            }
            continue;
        }
        let is_allowed = s.is_punct(Some(j), b"}")
            || s.is_keyword(Some(j), b"else")
            || t.kind == Kind::OpenTag && t.value != b"<?=";
        if !is_allowed {
            return None;
        }
    }
    Some(s.detect_indent(i))
}

fn is_newline(s: &Stream, i: usize) -> bool {
    s.kind(i) == Kind::Whitespace && s.at(i).value.contains(&b'\n')
}

/// Moves the lines of a predicate after its first one along with it.
fn reindent_predicate(s: &mut Stream, start: usize, end: usize, indent: &[u8]) -> bool {
    let old = s.detect_indent(start);
    if old == indent {
        return false;
    }
    let mut changed = false;
    for i in start + 1..end {
        if s.kind(i) != Kind::Whitespace {
            continue;
        }
        let v = &s.at(i).value;
        let Some(line_break) = v.iter().rposition(|&c| c == b'\n') else {
            continue;
        };
        let (kept, line_indent) = v.split_at(line_break + 1);
        if let Some(rest) = line_indent.strip_prefix(old.as_slice()) {
            let moved = [kept, indent, rest].concat();
            s.set_value(i, moved);
            changed = true;
        }
    }
    changed
}
