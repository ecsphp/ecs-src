use super::slevomat_long_type_hints::{column, expand_tabs};
use crate::calls::relex;
use crate::class_statements::{StatementKind, class_statements};
use crate::definition_lists::{doc_comment, join, line_start, separators, split};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::line_end;
use crate::phpcs::spaces_to_tabs;
use crate::stream::Stream;

/// Splits a list of properties: "public $a, $b;" to "public $a; public $b;", one per line.
pub struct DisallowMultiPropertyDefinition;

impl Fixer for DisallowMultiPropertyDefinition {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\DisallowMultiPropertyDefinitionSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/DisallowMultiPropertyDefinitionSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let eol = line_end(s);
        let mut properties: Vec<(usize, usize)> = class_statements(s)
            .into_iter()
            .flatten()
            .filter(|m| m.kind == StatementKind::Property)
            .map(|m| (m.start, m.key))
            .collect();
        properties.sort_by_key(|&(start, _)| std::cmp::Reverse(start));
        let mut changed = false;
        for (start, variable) in properties {
            changed |= split_properties(s, start, variable, eol);
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn split_properties(s: &mut Stream, start: usize, variable: usize, eol: &[u8]) -> bool {
    let Some((semicolon, commas)) = separators(s, variable) else {
        return false;
    };
    let last = s.prev_meaningful(variable).unwrap_or(start);
    let indent = expand_tabs(&line_start(s, start), 0, eol);
    let doc = doc_comment(s, variable).map_or(Vec::new(), |doc| {
        let text = expand_tabs(&s.at(doc).value, column(s, doc), eol);
        [&indent, &text, eol].concat()
    });
    let mut definition = Vec::new();
    for t in &s.tokens()[start..=last] {
        definition.extend_from_slice(&t.value);
    }
    let definition = expand_tabs(&definition, column(s, start), eol);
    let head = [b";", eol, &doc, &indent, &definition, b" "].concat();
    split(s, semicolon, &commas, &spaces_to_tabs(&head));
    join(s, last, variable);
    true
}
