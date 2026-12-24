use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_classes::{Class, place_brace, space_declaration};
use crate::phpcs_file::DocPart;
use crate::phpcs_fixer::{PhpcsFixer, fix_file};
use crate::sniff_options::size;
use crate::stream::Stream;
use crate::token::Kind;

/// Like Psr2ClassDeclarationSniff, but the class and its closing brace start in
/// column 1, with one blank line after it.
#[derive(Clone, Copy)]
pub struct SquizClassDeclarationSniff {
    pub indent: usize,
}

impl Default for SquizClassDeclarationSniff {
    fn default() -> Self {
        Self { indent: 4 }
    }
}

impl Fixer for SquizClassDeclarationSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Classes\ClassDeclarationSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Classes/ClassDeclarationSniff.php")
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
            for mut class in (0..f.len()).filter_map(|i| Class::named_at(f, i)) {
                class.indent = self.indent;
                place_brace(f, &class);
                space_declaration(f, &class);
                clear_indent(f, class.keyword);
                if let Some(close) = f.closer(class.open) {
                    space_closer(f, close);
                }
            }
        })
    }
}

fn clear_indent(f: &PhpcsFixer, keyword: usize) {
    if keyword < 2 || !f.is_space(keyword - 1) || f.content(keyword - 1) == f.eol {
        return;
    }
    if !f.is_any_keyword(keyword - 2, &[b"abstract", b"final", b"readonly"]) {
        f.clear(keyword - 1);
    }
}

fn space_closer(f: &PhpcsFixer, close: usize) {
    let is_behind =
        |i: usize| f.line(i) == f.line(close) && (f.kind(i) == Kind::Comment || f.is_annotation(i));
    let next = f.next(close + 1, |i| !f.is_space(i) && !is_behind(i));
    let last = f.prev_non_space(close).unwrap_or(0);
    let next_is_behind = next.filter(|&next| f.line(next) == f.line(close));
    if next_is_behind.is_some() || f.line(last) == f.line(close) {
        if let Some(next) = next_is_behind {
            f.prepend(next, f.eol);
        }
        if f.line(last) == f.line(close) {
            f.prepend(close, f.eol);
        }
    } else if f.is_space(close - 1)
        && f.content(close - 1) != f.eol
        && f.line(close - 1) == f.line(close)
    {
        f.clear(close - 1);
    }

    let Some(next) = next.filter(|_| next_is_behind.is_none()) else {
        return;
    };
    let distance = f.line(next) - f.line(close);
    if distance == 2 || precedes_function(f, next) {
        return;
    }
    if distance == 1 {
        f.prepend(f.first_on_line(next), f.eol);
        return;
    }
    f.changeset(|| {
        for i in (close + 1..next).filter(|&i| f.line(i) > f.line(close) + 1) {
            if f.line(i) == f.line(next) {
                break;
            }
            f.clear(i);
        }
    });
}

/// After doc comments and attributes comes a function.
fn precedes_function(f: &PhpcsFixer, start: usize) -> bool {
    let mut next = Some(start);
    while let Some(i) = next {
        let end = if f.doc(i) == Some(DocPart::Open) {
            f.next(i, |j| f.doc(j) == Some(DocPart::Close))
        } else if f.kind(i) == Kind::AttributeStart {
            f.closer(i)
        } else {
            return f.is_keyword(i, b"function");
        };
        next = end.and_then(|end| f.next_non_space(end + 1));
    }
    false
}
