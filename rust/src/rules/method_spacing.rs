use crate::array_items::{line_indent, set_space_after};
use crate::calls::relex;
use crate::class_statements::{ClassStatement, StatementKind, class_statements, line_breaks};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::spaces_to_tabs;
use crate::phpcs::{expand_tabs, is_doc_block, line_end};
use crate::stream::Stream;
use crate::token::Kind;

/// Puts one blank line between methods.
pub struct MethodSpacing;

impl Fixer for MethodSpacing {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\MethodSpacingSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/MethodSpacingSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let eol = line_end(s);
        let mut spaces = Vec::new();
        for body in class_statements(s) {
            for pair in body.windows(2) {
                if pair.iter().all(|m| m.kind == StatementKind::Method)
                    && let Some(space) = space_between(s, &pair[0], &pair[1], eol)
                {
                    spaces.push((pair[0].end, space));
                }
            }
        }
        spaces.sort_by_key(|&(end, _)| std::cmp::Reverse(end));
        for (end, space) in &spaces {
            set_space_after(s, *end, space);
        }
        if !spaces.is_empty() {
            relex(s);
        }
        !spaces.is_empty()
    }
}

/// The space to put between the methods, None to leave it.
fn space_between(
    s: &Stream,
    method: &ClassStatement,
    next: &ClassStatement,
    eol: &[u8],
) -> Option<Vec<u8>> {
    let after = method.end + 1;
    let first = s.next_non_whitespace(method.end)?;
    let space = &s.tokens()[after..first];
    let space = space.first().map_or(&b""[..], |t| &t.value);
    let blank_line = [eol, eol].concat();
    if line_breaks(s, after, next.key) == 0 {
        if s.at(first).is_comment() {
            return None;
        }
        let indent = expand_tabs(&line_indent(s, method.key), 0).0;
        return Some([blank_line, spaces_to_tabs(&indent)].concat());
    }

    let mut before = (after..next.key).rev();
    let start = if let Some(doc) = before.clone().find(|&i| is_doc_block(s.at(i))) {
        if line_breaks(s, doc + 1, next.key) != 1 {
            return None;
        }
        doc
    } else if let Some(attribute) = before.find(|&i| s.kind(i) == Kind::AttributeStart) {
        let mut start = attribute;
        while let Some(before) = s
            .prev_non_whitespace(start)
            .and_then(|p| s.attribute_start_of(p))
        {
            start = before;
        }
        start
    } else {
        next.key
    };
    if first > start || line_breaks(s, first, start) > 0 {
        return None;
    }
    match space.iter().filter(|&&c| c == b'\n').count() {
        0 => {
            let indent = expand_tabs(&line_indent(s, method.key), 0).0;
            Some([&blank_line, &spaces_to_tabs(&indent), space].concat())
        }
        1 => Some([eol, space].concat()),
        2 => None,
        _ => {
            let last = space.iter().rposition(|&c| c == b'\n')?;
            Some([&blank_line, &space[last + 1..]].concat())
        }
    }
}
