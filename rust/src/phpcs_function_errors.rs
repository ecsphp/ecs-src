//! What the FunctionComment sniffs of PEAR and Squiz find and cannot fix.

use crate::phpcs_comments::{Param, doc_end, is_inherited, param_text, suggest_type, type_len};
use crate::phpcs_file::{DocPart, PhpcsFile, find, trim};
use crate::phpcs_parameters::{Parameter, parameters};
use crate::phpcs_report::{Report, declaration_name, text};
use crate::token::Kind;

/// Types that need no type hint.
const DOC_TYPES: &[&str] = &["array", "resource", "callable"];

pub struct FunctionErrors<'a> {
    pub is_squiz: bool,
    pub skips_inheritdoc: bool,
    /// Methods that need no @return.
    pub special_methods: &'a [String],
}

/// The doc comment of a function.
struct Doc {
    function: usize,
    start: usize,
    end: usize,
    tags: Vec<usize>,
}

impl Doc {
    fn tags<'a>(&'a self, f: &'a PhpcsFile, name: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
        let tags = self.tags.iter().copied();
        tags.filter(move |&tag| f.content(tag) == name)
    }

    /// The texts of the tag on its next lines.
    fn more_text<'a>(&self, f: &'a PhpcsFile, tag: usize) -> impl Iterator<Item = &'a [u8]> {
        let next = self.tags.iter().copied().find(|&next| next > tag);
        (tag + 3..next.unwrap_or(self.end))
            .filter(|&i| f.doc(i) == Some(DocPart::Text))
            .map(|i| f.content(i))
    }
}

impl FunctionErrors<'_> {
    pub fn check(&self, f: &PhpcsFile, report: &mut Report, function: usize) {
        let end = doc_end(f, function);
        if end.is_some_and(|end| f.is_plain_comment(end)) {
            let message = "You must use \"/**\" style comments for a function comment";
            report.add(function, "WrongStyle", message);
            return;
        }
        let Some(end) = end.filter(|&end| f.doc(end) == Some(DocPart::Close)) else {
            let name = declaration_name(f, function).unwrap_or_default();
            let message = format!("Missing doc comment for function {name}()");
            report.add(function, "Missing", message);
            return;
        };
        let start = f.doc_opener(end);
        let is_tag = |&i: &usize| f.doc(i) == Some(DocPart::Tag);
        let doc = Doc {
            function,
            start,
            end,
            tags: (start..end).filter(is_tag).collect(),
        };
        for tag in doc.tags(f, b"@see") {
            let content = (tag..end).find(|&i| f.doc(i) == Some(DocPart::Text));
            if content.is_none_or(|content| f.line(content) != f.line(tag)) {
                let message = "Content missing for @see tag in function comment";
                report.add(tag, "EmptySees", message);
            }
        }
        if self.skips_inheritdoc && is_inherited(f, end) {
            return;
        }
        self.check_return(f, report, &doc);
        self.check_throws(f, report, &doc);
        self.check_params(f, report, &doc);
    }

    fn check_return(&self, f: &PhpcsFile, report: &mut Report, doc: &Doc) {
        let mut returns = doc.tags(f, b"@return");
        let first = returns.next();
        if let Some(second) = returns.next() {
            let message = "Only 1 @return tag is allowed in a function comment";
            report.add(second, "DuplicateReturn", message);
            return;
        }
        let Some(tag) = first else {
            let name = declaration_name(f, doc.function);
            if name.is_none_or(|name| !self.special_methods.contains(&name)) {
                let message = "Missing @return tag in function comment";
                report.add(doc.end, "MissingReturn", message);
            }
            return;
        };
        let Some(text) = param_text(f, tag).filter(|&text| text != b"0") else {
            let message = "Return type missing for @return tag in function comment";
            report.add(tag, "MissingReturnType", message);
            return;
        };
        if self.is_squiz {
            check_returned(f, report, doc.function, tag, &text[..type_len(text, true)]);
        }
    }

    fn check_throws(&self, f: &PhpcsFile, report: &mut Report, doc: &Doc) {
        for tag in doc.tags(f, b"@throws") {
            let Some(text) = param_text(f, tag) else {
                let what = if self.is_squiz {
                    "type and comment"
                } else {
                    "type"
                };
                let message =
                    format!("Exception {what} missing for @throws tag in function comment");
                report.add(tag, "InvalidThrows", message);
                continue;
            };
            if !self.is_squiz {
                continue;
            }
            let class = text.iter().position(u8::is_ascii_whitespace);
            let comment = trim(&text[class.unwrap_or(text.len())..]);
            if comment.is_empty() {
                let message = "Comment missing for @throws tag in function comment";
                report.add(tag, "EmptyThrows", message);
                continue;
            }
            if comment[0].is_ascii_lowercase() {
                let message = "@throws tag comment must start with a capital letter";
                report.add(tag + 2, "ThrowsNotCapital", message);
            }
            let last = doc.more_text(f, tag).last().unwrap_or(comment);
            if !last.ends_with(b".") {
                let message = "@throws tag comment must end with a full stop";
                report.add(tag + 2, "ThrowsNoFullStop", message);
            }
        }
    }

    fn check_params(&self, f: &PhpcsFile, report: &mut Report, doc: &Doc) {
        let mut params = Vec::new();
        for tag in doc.tags(f, b"@param") {
            let content = param_text(f, tag);
            let mut param = Param::new(content.unwrap_or_default());
            if content.is_none_or(|v| self.is_squiz && v.starts_with(b"$")) {
                param = Param::default();
                report.add(tag, "MissingParamType", "Missing parameter type");
            } else if param.variable.is_none() {
                report.add(tag, "MissingParamName", "Missing parameter name");
            } else if param.comment.is_none() {
                report.add(tag, "MissingParamComment", "Missing parameter comment");
            }
            params.push((tag, param));
        }

        let open = f.scopes().paren_closer(doc.function);
        let open = open.and_then(|close| f.partner(close));
        let real = open.map_or(Vec::new(), |open| parameters(f, open));
        let mut found = Vec::new();
        for (n, (tag, param)) in params.iter().enumerate() {
            let real = real.get(n);
            if self.is_squiz {
                if trim(param.types).is_empty() {
                    continue;
                }
                check_type_hint(report, doc.function, param, real);
            }
            let Some(variable) = param.variable else {
                continue;
            };
            let mut variable = String::from_utf8_lossy(variable).into_owned();
            let is_reference = self.is_squiz && variable.starts_with('&');
            if is_reference {
                variable.remove(0);
            }
            if let Some(real) = real {
                let name = name(f, real);
                if is_reference && name == variable && !real.is_reference {
                    let message = format!(
                        "Doc comment for parameter {variable} is prefixed with \"&\" but parameter is not passed by reference"
                    );
                    report.add(*tag, "ParamNameUnexpectedAmpersandPrefix", message);
                }
                if name != variable {
                    let (code, what) = if name.eq_ignore_ascii_case(&variable) {
                        ("ParamNameNoCaseMatch", "case of actual")
                    } else {
                        ("ParamNameNoMatch", "actual")
                    };
                    let message = format!(
                        "Doc comment for parameter {variable} does not match {what} variable name {name}"
                    );
                    report.add(*tag, code, message);
                }
            } else if !variable.ends_with(",...") {
                report.add(*tag, "ExtraParamComment", "Superfluous parameter comment");
            }
            found.push(variable);
            if self.is_squiz {
                check_comment(f, report, doc, *tag, param);
            }
        }
        for name in real.iter().map(|real| name(f, real)) {
            if !found.contains(&name) {
                let message = format!("Doc comment for parameter \"{name}\" missing");
                report.add(doc.start, "MissingParamTag", message);
            }
        }
    }
}

/// The function returns something when its doc comment says so.
fn check_returned(f: &PhpcsFile, report: &mut Report, function: usize, tag: usize, types: &[u8]) {
    let is_void = types == b"void";
    let mut names = types.split(|&c| c == b'|');
    if !is_void && (types == b"mixed" || types == b"never" || names.any(|name| name == b"void")) {
        return;
    }
    let Some(close) = f.scope_closer(function) else {
        return;
    };
    let mut i = function;
    // "yield from" is one token
    let returns = |i: usize| {
        f.is_keyword(i, b"return")
            || f.kind(i) == Kind::Keyword && f.orig(i).to_ascii_lowercase().starts_with(b"yield")
    };
    while i < close && !returns(i) {
        if (f.is_keyword(i, b"function") && f.is_closure(i) || f.is_anonymous_class(i))
            && let Some(end) = f.scope_closer(i)
        {
            i = end;
        }
        i += 1;
    }
    if i >= close {
        if !is_void {
            let message = "Function return type is not void, but function has no return statement";
            report.add(tag, "InvalidNoReturn", message);
        }
        return;
    }
    let returns_nothing = f.next_non_space(i + 1).is_some_and(|next| f.is(next, b";"));
    if is_void && !returns_nothing {
        let message = "Function return type is void, but function contains return statement";
        report.add(tag, "InvalidReturnVoid", message);
    } else if !is_void && returns_nothing {
        let message = "Function return type is not void, but function is returning void here";
        report.add(i, "InvalidReturnNotVoid", message);
    }
}

/// The type hint is the only type in the doc comment.
fn check_type_hint(report: &mut Report, function: usize, param: &Param, real: Option<&Parameter>) {
    let types = trim(param.types);
    let Some(real) = real.filter(|_| !types.contains(&b'|')) else {
        return;
    };
    let suggested = suggest_type(types.strip_prefix(b"?").unwrap_or(types));
    let contains = |v: &[u8]| find(&suggested, v).is_some();
    let suggested = String::from_utf8_lossy(&suggested);
    let hint = match &*suggested {
        "integer" => "int",
        "boolean" => "bool",
        _ if contains(b"array") || suggested.ends_with("[]") => "array",
        _ if contains(b"callable") || contains(b"callback") => "callable",
        name if DOC_TYPES.contains(&name) => "",
        name => name,
    };
    let found = &real.type_hint;
    let variable = String::from_utf8_lossy(param.variable.unwrap_or_default());
    if hint.is_empty() {
        if !found.is_empty() {
            let message = format!("Unknown type hint \"{found}\" found for {variable}");
            report.add(function, "InvalidTypeHint", message);
        }
        return;
    }
    if variable.is_empty() {
        return;
    }
    if found.is_empty() {
        let code = match hint {
            "string" | "int" | "float" | "bool" => "ScalarTypeHintMissing",
            _ => "TypeHintMissing",
        };
        let message = format!("Type hint \"{hint}\" missing for {variable}");
        report.add(function, code, message);
        return;
    }
    // without the namespace
    let start = hint.len().saturating_sub(found.len());
    let short = &hint.as_bytes()[start..];
    let found_type = found.as_bytes();
    if found_type != short && found_type.strip_prefix(b"?") != Some(short) {
        let message = format!("Expected type hint \"{hint}\"; found \"{found}\" for {variable}");
        report.add(function, "IncorrectTypeHint", message);
    }
}

fn check_comment(f: &PhpcsFile, report: &mut Report, doc: &Doc, tag: usize, param: &Param) {
    let Some((_, line)) = param.comment else {
        return;
    };
    let mut comment = line.to_vec();
    for more in doc.more_text(f, tag) {
        comment.push(b' ');
        comment.extend_from_slice(more);
    }
    let first = str::from_utf8(&comment).ok().and_then(|v| v.chars().next());
    if first.is_some_and(|c| c.is_lowercase() || !c.is_alphabetic()) {
        let message = "Parameter comment must start with a capital letter";
        report.add(tag, "ParamCommentNotCapital", message);
    }
    if !comment.is_empty() && !comment.ends_with(b".") {
        let message = "Parameter comment must end with a full stop";
        report.add(tag, "ParamCommentFullStop", message);
    }
}

fn name(f: &PhpcsFile, param: &Parameter) -> String {
    let dots = if param.is_variadic { "..." } else { "" };
    format!("{dots}{}", text(f, param.name))
}
