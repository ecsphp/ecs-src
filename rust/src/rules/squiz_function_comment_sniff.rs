use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_comments::{
    Param, function_doc, is_inherited, param_text, split_types, suggest_type, suggest_types,
    type_len,
};
use crate::phpcs_file::{DocPart, PhpcsFile, spaces};
use crate::phpcs_fixer::{PhpcsFixer, fix_tokens};
use crate::phpcs_function_errors::FunctionErrors;
use crate::phpcs_report::{CodingError, Report, is_visible};
use crate::sniff_options::flag;
use crate::stream::Stream;

/// Like PearFunctionCommentSniff, and writes the types of @param and @return the
/// long way: "int" becomes "integer".
pub struct SquizFunctionCommentSniff {
    /// All functions without it.
    pub minimum_visibility: Option<String>,
    /// Methods that need no @return.
    pub special_methods: Vec<String>,
    /// Leaves the tags behind {@inheritdoc} as they are.
    pub skip_if_inheritdoc: bool,
}

impl Default for SquizFunctionCommentSniff {
    fn default() -> Self {
        Self {
            minimum_visibility: None,
            special_methods: vec!["__construct".to_string(), "__destruct".to_string()],
            skip_if_inheritdoc: false,
        }
    }
}

impl Fixer for SquizFunctionCommentSniff {
    fn name(&self) -> &'static str {
        r"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\FunctionCommentSniff"
    }

    fn source_url(&self) -> String {
        format!("{PHPCS_SOURCE_BASE}Standards/Squiz/Sniffs/Commenting/FunctionCommentSniff.php")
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
            skip_if_inheritdoc: flag(options, "skipIfInheritdoc", self.skip_if_inheritdoc),
        }))
    }

    fn reports(&self) -> bool {
        true
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, self.name());
        let errors = FunctionErrors {
            is_squiz: true,
            skips_inheritdoc: self.skip_if_inheritdoc,
            special_methods: &self.special_methods,
        };
        for i in (0..f.len()).filter(|&i| self.is_checked(f, i)) {
            errors.check(f, &mut report, i);
        }
        report.into_errors()
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let is_checked = |f: &PhpcsFile, i| self.is_checked(f, i);
        let skips = self.skip_if_inheritdoc;
        fix_tokens(s, is_checked, |f, i| fix_comment(f, i, skips))
    }
}

impl SquizFunctionCommentSniff {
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
    /// The description on the line of the tag.
    comment: &'a [u8],
    /// The texts on the next lines, with their indent.
    lines: Vec<(usize, usize)>,
}

fn fix_comment(f: &PhpcsFixer, i: usize, skips_inheritdoc: bool) {
    let Some((end, tags)) = function_doc(f, i) else {
        return;
    };
    if skips_inheritdoc && is_inherited(f, end) {
        return;
    }
    fix_return(f, &tags);
    let mut params = Vec::new();
    for (n, &tag) in tags.iter().enumerate() {
        if f.content(tag) == b"@param"
            && let Some(text) = param_text(f, tag)
        {
            let mut param = Param::new(text);
            if text[0] == b'$' {
                param.variable = None;
            }
            let next = tags.get(n + 1).copied().unwrap_or(end);
            params.push(AlignedParam::new(f, tag, &param, next));
        }
    }
    let types = params.iter().map(|p| p.types.len()).max().unwrap_or(0);
    let variables = params.iter().map(|p| p.variable.len()).max().unwrap_or(0);
    for param in params.iter().filter(|p| !p.types.is_empty()) {
        let names = param.types.split(|&c| c == b'|');
        let names = names.filter(|name| !name.is_empty());
        let names = names.map(|name| suggest_type(name.strip_prefix(b"?").unwrap_or(name)));
        let suggested = names.collect::<Vec<_>>().join(&b'|');
        if suggested != param.types {
            let shift = param.types.len().cast_signed() - suggested.len().cast_signed();
            param.rewrite(
                f,
                &suggested,
                (param.type_space, param.variable_space),
                shift,
            );
        }
        if param.variable.is_empty() {
            continue;
        }
        let type_space = types - param.types.len() + 1;
        if param.type_space != type_space {
            let shift = param.type_space.cast_signed() - type_space.cast_signed();
            param.rewrite(f, param.types, (type_space, param.variable_space), shift);
        }
        if param.comment.is_empty() && param.lines.is_empty() {
            continue;
        }
        let variable_space = variables - param.variable.len() + 1;
        if param.variable_space != variable_space {
            let shift = param.variable_space.cast_signed() - variable_space.cast_signed();
            param.rewrite(f, param.types, (param.type_space, variable_space), shift);
        }
    }
}

/// Unless the function has several @return tags.
fn fix_return(f: &PhpcsFixer, tags: &[usize]) {
    let mut returns = tags.iter().filter(|&&tag| f.content(tag) == b"@return");
    let (Some(&tag), None) = (returns.next(), returns.next()) else {
        return;
    };
    let Some(text) = param_text(f, tag).filter(|&text| text != b"0") else {
        return;
    };
    let (types, rest) = text.split_at(type_len(text, true));
    let suggested = suggest_types(types);
    if suggested != types {
        let rest = if rest.starts_with(b" ") { rest } else { b"" };
        f.replace(tag + 2, [&suggested, rest].concat());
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
            comment: b"",
            lines: Vec::new(),
        };
        if let Some((space, comment)) = param.comment.filter(|_| param.variable.is_some()) {
            out.variable_space = space.len();
            out.comment = comment;
            let is_text = |&i: &usize| f.doc(i) == Some(DocPart::Text);
            for i in (tag + 3..next).filter(is_text) {
                let has_indent = f.doc(i - 1) == Some(DocPart::Space);
                out.lines
                    .push((i, if has_indent { f.length(i - 1) } else { 0 }));
            }
        }
        out
    }

    /// Writes the tag with other types or space in it, and moves the next lines
    /// of the description to the left.
    fn rewrite(
        &self,
        f: &PhpcsFixer,
        types: &[u8],
        (type_space, variable_space): (usize, usize),
        shift: isize,
    ) {
        let space = [spaces(type_space), spaces(variable_space)];
        let parts = [types, &space[0], self.variable, &space[1], self.comment];
        f.changeset(|| {
            f.replace(self.tag + 2, parts.concat());
            for &(text, indent) in self.lines.iter().filter(|(_, indent)| *indent > 0) {
                let indent = indent.cast_signed() - shift;
                if indent > 0 || types != self.types {
                    f.replace(text - 1, spaces(indent.try_into().unwrap_or(0)));
                }
            }
        });
    }
}
