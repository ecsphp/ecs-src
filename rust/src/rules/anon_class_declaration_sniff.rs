use std::path::Path;

use super::psr2_class_declaration_sniff::report_modifier;
use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_calls::trim_arguments;
use crate::phpcs_classes::{Class, place_closer, space_declaration};
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_file::spaces;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::phpcs_functions::{
    break_after_commas, break_before_closer, has_argument_on_next_line, indent_parameters,
};
use crate::phpcs_report::{CodingError, Report};
use crate::sniff_options::size;
use crate::stream::Stream;

/// Checks the space in the declaration of an anonymous class, with its arguments on
/// lines of their own once they take several.
#[derive(Clone, Copy)]
pub struct AnonClassDeclarationSniff {
    pub indent: usize,
}

impl Default for AnonClassDeclarationSniff {
    fn default() -> Self {
        Self { indent: 4 }
    }
}

impl Fixer for AnonClassDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Classes\AnonClassDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PSR12/Sniffs/Classes/AnonClassDeclarationSniff.php")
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
            for mut class in (0..f.len()).filter_map(|i| Class::anonymous_at(f, i)) {
                class.indent = self.indent;
                space_declaration(f, &class);
                place_closer(f, class.open);
                if let Some((open, close)) = class.arguments {
                    if has_argument_on_next_line(f, class.keyword, open, false) {
                        break_after_commas(f, open, false);
                        break_before_closer(f, close);
                        indent_parameters(f, class.keyword, (open, close), close, self.indent);
                    } else if open + 1 != close {
                        trim_arguments(f, open, close);
                    }
                    space_commas(f, open, close);
                }
                place_brace(f, &class);
            }
        })
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        for class in (0..f.len()).filter_map(|i| Class::anonymous_at(f, i)) {
            report_modifier(f, &class, &mut report);
        }
        report.into_errors()
    }
}

/// One space after each "," and none before it.
fn space_commas(f: &PhpcsFixer, open: usize, close: usize) {
    let mut i = open;
    while i + 1 < close {
        i += 1;
        if f.is_keyword(i, b"fn") {
            i = f.scope_closer(i).map_or(i, |end| end - 1);
            continue;
        }
        if f.is_any_keyword(i, &[b"function", b"match"]) || f.is_anonymous_class(i) {
            i = f.scope_closer(i).unwrap_or(i);
            continue;
        }
        if f.is_short_array(i) {
            i = f.closer(i).unwrap_or(i);
            continue;
        }
        if !f.is(i, b",") || f.outer_paren(i) != Some(open) {
            continue;
        }
        let prev = f.prev_effective(i).unwrap_or(0);
        if f.is_space(i - 1) && !f.toks[prev].heredoc {
            f.changeset(|| {
                if f.line(prev) == f.line(i) {
                    f.clear(i - 1);
                } else {
                    f.append(prev, b",");
                    f.clear(i);
                }
            });
        }
        if !f.is_space(i + 1) {
            if i + 1 != close {
                f.append(i, b" ");
            }
        } else if f.length(i + 1) > 1
            && f.next_effective(i + 1)
                .is_some_and(|next| f.line(next) == f.line(i))
        {
            f.replace(i + 1, b" ");
        }
    }
}

/// Keeps the "{" off a blank line, and puts it on its own line when the
/// interfaces take several.
fn place_brace(f: &PhpcsFixer, class: &Class) {
    let (keyword, open) = (class.keyword, class.open);
    if f.line(open) == f.line(keyword) {
        return;
    }
    let last = f.prev_non_space(open).unwrap_or(0);
    let list = (keyword..open)
        .rev()
        .find(|&i| f.is_keyword(i, b"implements"));
    if list.is_some_and(|list| f.line(list) != f.line(open)) && f.line(last) == f.line(open) {
        let indent = f.column(f.first_text_on_line(keyword)) - 1;
        f.changeset(|| {
            if f.is_space(last + 1) {
                f.clear(last + 1);
            }
            f.append(last, f.eol);
            f.prepend(open, &spaces(indent));
        });
    }
    if f.line(open) > f.line(last) + 1 {
        f.changeset(|| {
            for i in (last + 1..open).filter(|&i| f.line(i) != f.line(last)) {
                if f.line(i) == f.line(open) {
                    break;
                }
                f.clear(i);
            }
        });
    }
}
