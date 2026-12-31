use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_comments::{Param, function_doc, param_text, split_types};
use crate::phpcs_file::{DocPart, PhpcsFile, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_function_errors::FunctionErrors;
use crate::phpcs_report::{CodingError, Report, is_visible};
use crate::stream::Stream;

/// Removes blank lines between a function and its doc comment and aligns the
/// names and descriptions of the @param tags.
pub struct PearFunctionCommentSniff {
    /// All functions without it.
    pub minimum_visibility: Option<String>,
    /// Methods that need no @return.
    pub special_methods: Vec<String>,
}

impl Default for PearFunctionCommentSniff {
    fn default() -> Self {
        Self {
            minimum_visibility: None,
            special_methods: vec!["__construct".to_string(), "__destruct".to_string()],
        }
    }
}

impl Fixer for PearFunctionCommentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\FunctionCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/PEAR/Sniffs/Commenting/FunctionCommentSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_opposite(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let visibility = options.get("minimumVisibility").and_then(Value::as_str);
        let methods = options.get("specialMethods").and_then(Value::as_strings);
        let methods = methods.map(|methods| methods.into_iter().map(String::from).collect());
        Some(Box::new(Self {
            special_methods: methods.unwrap_or_else(|| self.special_methods.clone()),
            minimum_visibility: visibility.map(String::from),
        }))
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        let errors = FunctionErrors {
            is_squiz: false,
            skips_inheritdoc: false,
            special_methods: &self.special_methods,
        };
        for i in (0..f.len()).filter(|&i| self.is_checked(f, i)) {
            errors.check(f, &mut report, i);
        }
        report.into_errors()
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let is_checked = |f: &PhpcsFile, i| self.is_checked(f, i);
        fix_tokens(s, is_checked, fix_comment)
    }
}

impl PearFunctionCommentSniff {
    fn is_checked(&self, f: &PhpcsFile, i: usize) -> bool {
        let minimum = self.minimum_visibility.as_deref().unwrap_or("private");
        f.is_named_function(i) && is_visible(f, i, minimum)
    }
}

struct AlignedParam<'a> {
    tag: usize,
    types: &'a [u8],
    type_space: usize,
    variable: &'a [u8],
    variable_space: usize,
    comment: Vec<u8>,
    /// The texts on the next lines.
    lines: Vec<usize>,
}

fn fix_comment(f: &PhpcsFixer, i: usize) {
    let Some((end, tags)) = function_doc(f, i) else {
        return;
    };
    let mut params = Vec::new();
    for (n, &tag) in tags.iter().enumerate() {
        if f.content(tag) == b"@param"
            && let Some(text) = param_text(f, tag)
        {
            let next = tags.get(n + 1).copied().unwrap_or(end);
            params.push(AlignedParam::new(f, tag, &Param::new(text), next));
        }
    }
    let types = params.iter().map(|p| p.types.len()).max().unwrap_or(0);
    let variables = params.iter().map(|p| p.variable.len()).max().unwrap_or(0);
    for param in params.iter().filter(|p| !p.variable.is_empty()) {
        let type_space = types - param.types.len() + 1;
        if !param.types.is_empty() && param.type_space != type_space {
            param.rewrite(f, type_space, param.variable_space);
        }
        if param.comment.is_empty() {
            continue;
        }
        let variable_space = variables - param.variable.len() + 1;
        if param.variable_space != variable_space {
            param.rewrite(f, param.type_space, variable_space);
        }
        param.align_lines(f);
    }
}

impl<'a> AlignedParam<'a> {
    fn new(f: &PhpcsFile, tag: usize, param: &Param<'a>, next: usize) -> Self {
        let (types, type_space) = split_types(param);
        let mut out = AlignedParam {
            tag,
            types,
            type_space,
            variable: param.variable.unwrap_or_default(),
            variable_space: 0,
            comment: Vec::new(),
            lines: Vec::new(),
        };
        if let Some((space, comment)) = param.comment {
            out.variable_space = space.len();
            out.comment = comment.to_vec();
            let is_text = |&i: &usize| f.doc(i) == Some(DocPart::Text);
            for i in (tag + 3..next).filter(is_text) {
                out.comment.push(b' ');
                out.comment.extend_from_slice(f.content(i));
                out.lines.push(i);
            }
        }
        out
    }

    /// Columns that the description has on its first line.
    fn comment_width(&self, f: &PhpcsFile) -> isize {
        let before = self.types.len() + self.type_space + self.variable.len() + self.variable_space;
        f.length(self.tag + 2).cast_signed() - before.cast_signed()
    }

    /// Writes the tag with other space in it and wraps the description again.
    fn rewrite(&self, f: &PhpcsFixer, type_space: usize, variable_space: usize) {
        let text = self.tag + 2;
        let mut out = self.types.to_vec();
        out.extend(spaces(type_space));
        out.extend_from_slice(self.variable);
        out.extend(spaces(variable_space));
        let mut line_break = f.eol.to_vec();
        line_break.extend(spaces(f.column(star(f, self.tag)) - 1));
        line_break.extend_from_slice(b"* ");
        line_break.extend(spaces(out.len() + f.length(text - 1) + f.length(text - 2)));
        out.extend(wrap(&self.comment, self.comment_width(f), &line_break));
        f.replace(text, out);
        if let Some(&last) = self.lines.last() {
            (text + 1..=last).for_each(|i| f.clear(i));
        }
    }

    /// Aligns the next lines of the description with the first.
    fn align_lines(&self, f: &PhpcsFixer) {
        let text = self.tag + 2;
        let end = (f.column(text) + f.length(text)).cast_signed();
        let start = end - self.comment_width(f);
        let before = f.column(star(f, self.tag)).cast_signed() + 1;
        let padding = spaces((start - before).try_into().unwrap_or(0));
        for &i in &self.lines {
            if f.column(i).cast_signed() == start {
                continue;
            }
            if f.doc(i - 1) == Some(DocPart::Space) {
                f.replace(i - 1, &*padding);
            } else {
                f.prepend(i, &padding);
            }
        }
    }
}

/// The "*" before the tag.
fn star(f: &PhpcsFile, tag: usize) -> usize {
    f.prev(tag, |i| f.doc(i) == Some(DocPart::Star))
        .unwrap_or(0)
}

/// PHP's wordwrap().
fn wrap(v: &[u8], width: isize, line_break: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let (mut start, mut space) = (0, 0);
    let mut i = 0;
    while i < v.len() {
        let is_too_long = (i - start).cast_signed() >= width;
        if i + line_break.len() < v.len() && v[i..].starts_with(line_break) {
            out.extend_from_slice(&v[start..i + line_break.len()]);
            i += line_break.len() - 1;
            start = i + 1;
            space = start;
        } else if v[i] == b' ' {
            if is_too_long {
                out.extend_from_slice(&v[start..i]);
                out.extend_from_slice(line_break);
                start = i + 1;
            }
            space = i;
        } else if is_too_long && start < space {
            out.extend_from_slice(&v[start..space]);
            out.extend_from_slice(line_break);
            start = space + 1;
            space = start;
        }
        i += 1;
    }
    out.extend_from_slice(&v[start..]);
    out
}
