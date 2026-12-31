use std::path::Path;

use super::pear_function_declaration_sniff::report_place_of_brace;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_functions::{
    Function, break_after_commas, has_argument_on_next_line, lay_out_parameters, place_brace,
    space_head,
};
use crate::phpcs_report::{CodingError, Report};
use crate::sniff_options::size;
use crate::stream::Stream;

/// Like PearFunctionDeclarationSniff, and puts each parameter on a line of its own
/// once they take several.
#[derive(Clone, Copy)]
pub struct MultiLineFunctionDeclarationSniff {
    pub indent: usize,
}

impl Default for MultiLineFunctionDeclarationSniff {
    fn default() -> Self {
        Self { indent: 4 }
    }
}

impl Fixer for MultiLineFunctionDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\MultiLineFunctionDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!(
            "{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Functions/MultiLineFunctionDeclarationSniff.php"
        )
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Self {
            indent: size(options, "indent", self.indent),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_file(s, |f| {
            for function in (0..f.len()).filter_map(|i| Function::at(f, i)) {
                space_head(f, &function);
                if spans_lines(f, &function) {
                    lay_out_parameters(f, &function, self.indent);
                    break_after_commas(f, function.open, true);
                    if let Some((open, _)) = function.capture_parens(f) {
                        break_after_commas(f, open, true);
                    }
                } else {
                    place_brace(f, &function);
                    join_closer(f, &function);
                }
            }
        })
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for function in (0..f.len()).filter_map(|i| Function::at(f, i)) {
            let spans_lines = spans_lines(f, &function);
            report_place_of_brace(f, &function, spans_lines, &mut report);
            let last = f.prev_non_space(function.close).unwrap_or(function.open);
            if !spans_lines && f.line(last) != f.line(function.close) && f.is_empty(last) {
                let message = "There must not be a newline before the closing parenthesis of a single-line function declaration";
                report.add(function.close, "CloseBracketNewLine", message);
            }
        }
        report.into_errors()
    }
}

fn spans_lines(f: &PhpcsFile, function: &Function) -> bool {
    let captures = function.captures.zip(function.capture_parens(f));
    has_argument_on_next_line(f, function.keyword, function.open, false)
        || captures.is_some_and(|(i, (open, _))| has_argument_on_next_line(f, i, open, false))
}

/// Removes a line break before the ")".
fn join_closer(f: &PhpcsFixer, function: &Function) {
    let close = function.close;
    let last = f.prev_non_space(close).unwrap_or(function.open);
    if f.line(last) != f.line(close) && !f.is_empty(last) {
        f.changeset(|| (last + 1..close).rev().for_each(|i| f.clear(i)));
    }
}
