use crate::calls::relex;
use crate::definition_lists::{doc_comment, join, line_start, separators, split};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::phpcs::line_end;
use crate::stream::Stream;

/// Splits a list of constants: "const A = 1, B = 2;" to "const A = 1; const B = 2;", one per line.
pub struct DisallowMultiConstantDefinition;

impl Fixer for DisallowMultiConstantDefinition {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\DisallowMultiConstantDefinitionSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/DisallowMultiConstantDefinitionSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let eol = line_end(s);
        let mut changed = false;
        for i in (0..s.len()).rev() {
            let is_constant = s.is_keyword(Some(i), b"const")
                && !s.is_member_name(i)
                && !s.is_any_keyword(s.prev_meaningful(i), &[b"use", b"function"]);
            changed |= is_constant && split_constants(s, i, eol);
        }
        if changed {
            relex(s);
        }
        changed
    }
}

fn split_constants(s: &mut Stream, constant: usize, eol: &[u8]) -> bool {
    let Some((semicolon, commas)) = separators(s, constant) else {
        return false;
    };
    let equal = (constant..commas[0]).find(|&i| s.is_punct(Some(i), b"="));
    let (Some(first), Some(name)) = (
        s.next_meaningful(constant),
        equal.and_then(|i| s.prev_meaningful(i)),
    ) else {
        return false;
    };

    let mut start = constant;
    let mut modifiers = Vec::new();
    while let Some(modifier) = s
        .prev_meaningful(start)
        .filter(|&p| s.is_any_keyword(Some(p), &[b"final", b"public", b"protected", b"private"]))
    {
        modifiers = [&s.at(modifier).value, &b" "[..], &modifiers].concat();
        start = modifier;
    }
    let indent = line_start(s, start);
    let doc = doc_comment(s, constant).map_or(Vec::new(), |doc| {
        [&indent[..], &s.at(doc).value, eol].concat()
    });
    let mut type_hint = Vec::new();
    if name != first {
        let end = s.prev_meaningful(name).unwrap_or(first);
        for t in &s.tokens()[first..=end] {
            type_hint.extend_from_slice(&t.value);
        }
        type_hint.push(b' ');
    }
    let head = [b";", eol, &doc, &indent, &modifiers, b"const ", &type_hint].concat();
    split(s, semicolon, &commas, &head);
    join(s, constant, first);
    true
}
