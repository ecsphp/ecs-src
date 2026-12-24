use crate::calls::{relex, space};
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::{expand_tabs, line_end};
use crate::statements::{breaks_between, condition, line_start, with_joined_space};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Puts all "&&" and "||" of a condition at the start or all at the end of its lines, as the first one is.
#[derive(Clone, Copy, Default)]
pub struct BooleanOperatorPlacementSniff {
    /// Where each operator has to be, None for where the first one is.
    allow_only: Option<Place>,
}

impl Fixer for BooleanOperatorPlacementSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\ControlStructures\BooleanOperatorPlacementSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/ControlStructures/BooleanOperatorPlacementSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut rule = *self;
        match options.get("allowOnly").and_then(Value::as_str) {
            Some("first") => rule.allow_only = Some(Place::First),
            Some("last") => rule.allow_only = Some(Place::Last),
            Some(_) => rule.allow_only = None,
            None => {}
        }
        Some(Box::new(rule))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let mut changed = false;
            for i in (0..s.len()).rev() {
                if s.is_any_keyword(Some(i), &[b"if", b"while", b"switch", b"elseif", b"match"])
                    && let Some((open, close)) = condition(s, i)
                {
                    changed |= place_operators(s, open, close, self.allow_only);
                }
            }
            if changed {
                relex(s);
            }
            changed
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Place {
    First,
    Last,
    Middle,
}

fn place_operators(s: &mut Stream, open: usize, close: usize, allow_only: Option<Place>) -> bool {
    let mut operators = Vec::new();
    for i in open + 1..close {
        if !s.is_any_punct(Some(i), &[b"&&", b"||"]) {
            continue;
        }
        let (Some(prev), Some(next)) = (s.prev_non_whitespace(i), s.next_non_whitespace(i)) else {
            return false;
        };
        let is_first = breaks_between(s, prev, i) > 0;
        let is_last = breaks_between(s, i, next) > 0;
        match (is_first, is_last) {
            (true, true) => {}
            (true, false) => operators.push((i, Place::First)),
            (false, true) => operators.push((i, Place::Last)),
            (false, false) => operators.push((i, Place::Middle)),
        }
    }
    let mut places = operators
        .iter()
        .map(|o| o.1)
        .filter(|&p| p != Place::Middle);
    let Some(first) = places.next() else {
        return false;
    };
    let wanted = allow_only.unwrap_or(first);
    if first == wanted && places.all(|place| place == wanted) {
        return false;
    }
    // the operator would become a part of the comment
    let follows_comment = |i: usize| {
        s.prev_non_whitespace(i)
            .is_some_and(|prev| s.at(prev).is_line_comment())
    };
    if wanted == Place::Last
        && operators
            .iter()
            .any(|&(i, place)| place == Place::First && follows_comment(i))
    {
        return false;
    }
    for (i, place) in operators.into_iter().rev() {
        if place != wanted {
            place_operator(s, i, wanted, place == Place::Middle);
        }
    }
    true
}

fn place_operator(s: &mut Stream, i: usize, wanted: Place, is_middle: bool) {
    let has_space = |s: &Stream, i: usize| s.kind(i) == Kind::Whitespace;
    let new_line = || {
        let line = expand_tabs(&line_start(s, i), 0).0;
        let spaces = line.iter().take_while(|c| c.is_ascii_whitespace()).count();
        let value = [line_end(s), &b" ".repeat(spaces)].concat();
        Token::new(Kind::Whitespace, value)
    };
    let operator = s.at(i).clone();
    match (wanted, is_middle) {
        (Place::Last, true) => {
            let line = new_line();
            if has_space(s, i + 1) {
                s.remove_at(i + 1);
            }
            s.insert_at(i + 1, line);
        }
        (Place::Last, false) => {
            if has_space(s, i + 1) {
                s.remove_at(i + 1);
            }
            s.remove_at(i);
            s.insert_slice_at(i - 1, vec![space(), operator]);
        }
        (_, true) => {
            let line = new_line();
            s.insert_at(i, line);
            if has_space(s, i - 1) {
                s.remove_at(i - 1);
            }
        }
        (_, false) => {
            // the operator, the line break and what comes next
            s.insert_slice_at(i + 2, vec![operator, space()]);
            s.remove_at(i);
            if has_space(s, i - 1) {
                s.remove_at(i - 1);
            }
        }
    }
}
