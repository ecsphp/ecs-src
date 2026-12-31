//! Sniffs that report what they cannot fix, and what several of them share.

use std::path::Path;

use crate::fixer::{Fixer, PHPCS_SOURCE_BASE, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs_file::{PhpcsFile, trim};
use crate::phpcs_scope::Code;
use crate::stream::Stream;
use crate::token::Kind;

/// Something that has to be fixed by hand.
#[derive(Debug, PartialEq, Eq)]
pub struct CodingError {
    pub line: usize,
    pub message: String,
    /// The rule with the code of the error: "...\TodoSniff.TaskFound".
    pub checker: String,
}

pub struct Report<'a> {
    file: &'a PhpcsFile,
    pub path: &'a Path,
    rule: &'static str,
    errors: Vec<CodingError>,
}

impl<'a> Report<'a> {
    pub fn new(file: &'a PhpcsFile, path: &'a Path, rule: &'static str) -> Self {
        Report {
            file,
            path,
            rule,
            errors: Vec::new(),
        }
    }

    pub fn into_errors(self) -> Vec<CodingError> {
        self.errors
    }

    /// Reports the line of the token at i.
    pub fn add(&mut self, i: usize, code: &str, message: impl Into<String>) {
        self.add_on_line(self.file.line(i), code, message);
    }

    pub fn add_on_line(&mut self, line: usize, code: &str, message: impl Into<String>) {
        self.errors.push(CodingError {
            line,
            message: message.into(),
            checker: format!("{}.{code}", self.rule),
        });
    }

    /// Reports the code without the name of the rule, as ECS does for a code
    /// that is the name of a class.
    pub fn add_as(&mut self, i: usize, code: &str, message: String) {
        self.errors.push(CodingError {
            line: self.file.line(i),
            message,
            checker: code.to_string(),
        });
    }
}

/// What check finds for the rule in the file at path.
pub fn find(
    rule: &'static str,
    f: &PhpcsFile,
    path: &Path,
    check: impl FnOnce(&PhpcsFile, &mut Report),
) -> Vec<CodingError> {
    let mut report = Report::new(f, path, rule);
    check(f, &mut report);
    report.into_errors()
}

/// A sniff that fixes nothing. It only runs when a config lists it.
pub trait ReportOnly: Send + Sync {
    const NAME: &'static str;

    fn check(&self, f: &PhpcsFile, report: &mut Report);

    /// The sniff can report something in the file at path.
    fn reports_on(&self, _: &Path) -> bool {
        true
    }

    /// The sniff with the options of an ECS config, None when it takes none.
    fn with_config(&self, _: &Value) -> Option<Box<dyn Fixer>> {
        None
    }
}

impl<T: ReportOnly> Fixer for T {
    fn name(&self) -> &'static str {
        T::NAME
    }

    fn source_url(&self) -> String {
        let (vendor, path) = T::NAME.split_once('\\').unwrap_or_default();
        let base = if vendor == "PHP_CodeSniffer" {
            PHPCS_SOURCE_BASE
        } else {
            SLEVOMAT_SOURCE_BASE
        };
        format!("{base}{}.php", path.replace('\\', "/"))
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_report_only(&self) -> bool {
        true
    }

    fn reports_on(&self, path: &Path) -> bool {
        ReportOnly::reports_on(self, path)
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        ReportOnly::with_config(self, options)
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut report = Report::new(f, path, T::NAME);
        self.check(f, &mut report);
        report.into_errors()
    }

    fn fix(&self, _: &mut Stream) -> bool {
        false
    }
}

const CLASS_LIKE: &[Code] = &["class", "interface", "trait", "enum"];

/// The source text of the token, for a message.
pub fn text(f: &PhpcsFile, i: usize) -> String {
    String::from_utf8_lossy(f.orig(i)).into_owned()
}

/// The keyword at i declares a class, interface, trait or enum, not an
/// anonymous class.
pub fn declares_class_like(f: &PhpcsFile, i: usize) -> bool {
    if !f.is_class_like(i) || f.is_member_access(f.prev_effective(i)) {
        return false;
    }
    if f.is_keyword(i, b"enum") {
        let next = f.next_effective(i + 1);
        return next.is_some_and(|next| f.kind(next) == Kind::Ident);
    }
    !is_new_class(f, i)
}

/// The "class" at i is behind a "new".
fn is_new_class(f: &PhpcsFile, i: usize) -> bool {
    let mut prev = f.prev_effective(i);
    while let Some(p) = prev {
        if f.kind(p) == Kind::AttributeEnd {
            prev = f.partner(p).and_then(|open| f.prev_effective(open));
        } else if f.is_keyword(p, b"readonly") {
            prev = f.prev_effective(p);
        } else {
            break;
        }
    }
    f.is_keyword(i, b"class") && f.is_keyword(prev, b"new")
}

/// The "class" at i has no name.
pub fn is_unnamed_class(f: &PhpcsFile, i: usize) -> bool {
    let next = f.next_effective(i + 1);
    f.scopes().codes[i] == "class" && next.is_none_or(|next| f.kind(next) != Kind::Ident)
}

/// The "function" at i belongs to a function or method with a name.
pub fn is_function(f: &PhpcsFile, i: usize) -> bool {
    f.scopes().codes[i] == "function" && !f.is_closure(i)
}

/// The token at i is a name without "\", also a keyword that names a function.
pub fn is_simple_name(f: &PhpcsFile, i: usize) -> bool {
    match f.kind(i) {
        Kind::Ident => f.scopes().codes[i] == "string" && !f.orig(i).contains(&b'\\'),
        Kind::Keyword => {
            let mut prev = f.prev_effective(i);
            if let Some(amp) = prev.filter(|&p| f.is(p, b"&")) {
                prev = f.prev_effective(amp);
            }
            f.is_keyword(prev, b"function")
        }
        _ => false,
    }
}

/// File::getDeclarationName.
pub fn declaration_name(f: &PhpcsFile, i: usize) -> Option<String> {
    let paren = f
        .scopes()
        .paren_closer(i)
        .and_then(|close| f.partner(close));
    let stop = paren.or(f.scopes().scopes[i].opener).unwrap_or(f.len());
    let name = (i..stop).find(|&j| is_simple_name(f, j))?;
    Some(text(f, name))
}

/// The token at i is a name, not a constant like "true" or "self".
pub fn is_plain_name(f: &PhpcsFile, i: usize) -> bool {
    const WORDS: &[&[u8]] = &[
        b"true", b"false", b"null", b"self", b"parent", b"exit", b"die", b"eval",
    ];
    if f.kind(i) != Kind::Ident {
        return false;
    }
    let name = f.orig(i).strip_prefix(b"\\").unwrap_or(f.orig(i));
    let prev = f.prev_effective(i);
    !WORDS.iter().any(|word| name.eq_ignore_ascii_case(word))
        || f.is_member_access(prev)
        || f.is_any_keyword(prev, &[b"function", b"const"])
}

pub fn is_boolean_operator(f: &PhpcsFile, i: usize) -> bool {
    f.is_any(i, &[b"&&", b"||"]) || f.is_any_keyword(i, &[b"and", b"or", b"xor"])
}

pub enum Place {
    /// The body of this class.
    Class(usize),
    /// Outside of any class.
    Outside,
    /// Somewhere else, like a function in a method.
    Other,
}

/// Where the function at i is declared.
pub fn place(f: &PhpcsFile, i: usize) -> Place {
    let scopes = f.scopes();
    let conditions = scopes.conditions(i);
    let is_class = |&&c: &&usize| CLASS_LIKE.contains(&scopes.codes[c]);
    match conditions.last() {
        Some(class) if is_class(&class) => Place::Class(*class),
        _ if conditions.iter().any(|c| is_class(&c)) => Place::Other,
        _ => Place::Outside,
    }
}

/// The name of the class at i, for a message.
pub fn class_name(f: &PhpcsFile, i: usize) -> String {
    if is_unnamed_class(f, i) {
        return "[Anonymous Class]".to_string();
    }
    declaration_name(f, i).unwrap_or_default()
}

#[derive(Default)]
pub struct Modifiers {
    /// Capitalized, for a message: "Public".
    pub visibility: Option<&'static str>,
    pub is_static: bool,
}

/// File::getMethodProperties.
pub fn modifiers(f: &PhpcsFile, i: usize) -> Modifiers {
    let mut found = Modifiers::default();
    for j in (1..i).rev().filter(|&j| !f.is_space(j)) {
        if f.is_plain_comment(j) {
            continue;
        }
        if f.is_keyword(j, b"static") {
            found.is_static = true;
        } else if f.is_closure(i) {
            break;
        } else if f.is_keyword(j, b"public") {
            found.visibility = Some("Public");
        } else if f.is_keyword(j, b"protected") {
            found.visibility = Some("Protected");
        } else if f.is_keyword(j, b"private") {
            found.visibility = Some("Private");
        } else if !f.is_any_keyword(j, &[b"final", b"abstract"]) {
            break;
        }
    }
    found
}

/// The function at i is as visible as the "minimumVisibility" option of a sniff.
pub fn is_visible(f: &PhpcsFile, i: usize, minimum: &str) -> bool {
    match modifiers(f, i).visibility {
        Some("Protected") => minimum != "public",
        Some("Private") => minimum != "public" && minimum != "protected",
        _ => true,
    }
}

/// Common::isCamelCaps; a strict name has no two capitals in a row.
pub fn is_camel_caps(name: &str, is_strict: bool) -> bool {
    let name = name.as_bytes();
    let is_upper = |i: usize| name.get(i).is_some_and(u8::is_ascii_uppercase);
    let starts_well = name.first().is_some_and(u8::is_ascii_lowercase)
        || (!is_strict && is_upper(0) && is_upper(1));
    starts_well
        && name.iter().all(u8::is_ascii_alphanumeric)
        && !(is_strict && (1..name.len()).any(|i| is_upper(i) && is_upper(i + 1)))
}

/// What follows the "__" of the name, in lower case.
pub fn magic_name(name: &str) -> Option<String> {
    let rest = name.strip_prefix("__")?;
    (!rest.is_empty() && !rest.starts_with('_')).then(|| rest.to_lowercase())
}

pub fn is_magic_method(name: &str) -> bool {
    matches!(
        name,
        "construct"
            | "destruct"
            | "call"
            | "callstatic"
            | "get"
            | "set"
            | "isset"
            | "unset"
            | "sleep"
            | "wakeup"
            | "serialize"
            | "unserialize"
            | "tostring"
            | "invoke"
            | "set_state"
            | "clone"
            | "debuginfo"
    )
}

/// The methods of SoapClient.
pub fn is_soap_method(name: &str) -> bool {
    matches!(
        name,
        "dorequest"
            | "getcookies"
            | "getfunctions"
            | "getlastrequest"
            | "getlastrequestheaders"
            | "getlastresponse"
            | "getlastresponseheaders"
            | "gettypes"
            | "setcookie"
            | "setlocation"
            | "setsoapheaders"
            | "soapcall"
    )
}

/// The name is that of the class, like a constructor of PHP 4.
pub fn is_named_after(name: &str, class: &str) -> bool {
    let (name, class) = (name.to_lowercase(), class.to_lowercase());
    name.strip_prefix('_').unwrap_or(&name) == class || name == class
}

/// Reports a comment where the token at i wants a number of spaces behind it.
pub fn report_comment_after(
    f: &PhpcsFile,
    report: &mut Report,
    i: usize,
    what: &str,
    (spacing, ignore_newlines): (usize, bool),
) {
    let Some(next) = f.next_effective(i + 1) else {
        return;
    };
    let is_ignored = ignore_newlines && f.line(next) != f.line(i);
    if !is_ignored && f.next_non_space(i + 1) != Some(next) {
        let plural = if spacing == 1 { "" } else { "s" };
        let message = format!("Expected {spacing} space{plural} after {what}; comment found");
        report.add(i, "CommentFound", message);
    }
}

/// Common::prepareForOutput, but for spaces.
pub fn show_breaks(text: &str) -> String {
    text.replace('\r', "\x1b[30;1m\\r\x1b[0m")
        .replace('\n', "\x1b[30;1m\\n\x1b[0m")
        .replace('\t', "\x1b[30;1m\\t\x1b[0m")
}

/// Comments with the word, like "TODO", and the task behind it.
pub fn report_tasks(f: &PhpcsFile, report: &mut Report, word: &str) {
    for i in 0..f.len() {
        if !matches!(f.kind(i), Kind::Comment | Kind::DocComment)
            || f.kind(i) == Kind::Comment && f.is_annotation(i)
        {
            continue;
        }
        let comment = String::from_utf8_lossy(f.content(i));
        let Some(task) = task(&comment, word) else {
            continue;
        };
        let message = format!("Comment refers to a {word} task");
        if task.is_empty() {
            report.add(i, "CommentFound", message);
        } else {
            report.add(i, "TaskFound", format!("{message} \"{task}\""));
        }
    }
}

fn task<'a>(comment: &'a str, word: &str) -> Option<&'a str> {
    let lower = comment.to_ascii_lowercase();
    let word = word.to_ascii_lowercase();
    let is_whole = |&(at, _): &(usize, &str)| {
        let after = comment[at + word.len()..].chars().next();
        !comment[..at].ends_with(char::is_alphabetic) && !after.is_some_and(char::is_alphabetic)
    };
    let (at, _) = lower.match_indices(&word).find(is_whole)?;
    let behind = &comment[at + word.len()..];
    let text = behind.find(char::is_alphabetic).unwrap_or(behind.len());
    let end = behind[text..].find('\n').map_or(behind.len(), |n| text + n);
    let task = std::str::from_utf8(trim(&behind.as_bytes()[..end])).unwrap_or_default();
    Some(task.trim_matches(|c| "-:[](). ".contains(c)))
}

/// Each declaration of these kinds that has another one behind it.
pub fn report_more_than_one(f: &PhpcsFile, report: &mut Report, keywords: &[&[u8]], message: &str) {
    let declares = |i: usize| f.is_any_keyword(i, keywords) && !is_new_class(f, i);
    for i in (0..f.len()).filter(|&i| declares(i)) {
        let open = f.next(i + 1, |j| f.is_any(j, &[b"{", b";"]));
        let close = open.filter(|&j| f.is(j, b"{")).and_then(|j| f.closer(j));
        if let Some(next) = f.next(close.unwrap_or(i) + 1, declares) {
            report.add(next, "MultipleFound", message);
        }
    }
}

/// Declarations with a name that does not end in the suffix.
pub fn report_missing_suffix(f: &PhpcsFile, report: &mut Report, suffix: &str) {
    let keyword = suffix.to_ascii_lowercase();
    for i in 0..f.len() {
        if !f.is_keyword(i, keyword.as_bytes()) || !declares_class_like(f, i) {
            continue;
        }
        let Some(next) = f.next_effective(i + 1) else {
            continue;
        };
        let name = f.orig(next);
        let end = &name[name.len().saturating_sub(suffix.len())..];
        if f.kind(next) == Kind::Ident && !end.eq_ignore_ascii_case(suffix.as_bytes()) {
            let name = text(f, next);
            let message =
                format!("{suffix} names must be suffixed with \"{suffix}\"; found \"{name}\"");
            report.add(i, "Missing", message);
        }
    }
}

/// The names of methods that PEAR and Squiz allow.
pub fn report_method_name(f: &PhpcsFile, report: &mut Report, i: usize, name: &str, class: &str) {
    let full_name = format!("{class}::{name}");
    if let Some(magic) = magic_name(name) {
        if is_magic_method(&magic) {
            return;
        }
        let message = format!(
            "Method name \"{full_name}\" is invalid; only PHP magic methods should be prefixed with a double underscore"
        );
        report.add(i, "MethodDoubleUnderscore", message);
    }
    if is_named_after(name, class) {
        return;
    }
    let visibility = modifiers(f, i).visibility;
    let is_private = visibility == Some("Private");
    if is_private && !name.starts_with('_') {
        let message =
            format!("Private method name \"{full_name}\" must be prefixed with an underscore");
        report.add(i, "PrivateNoUnderscore", message);
    }
    if let Some(visibility) = visibility
        && !is_private
        && name.starts_with('_')
    {
        let message = format!(
            "{visibility} method name \"{full_name}\" must not be prefixed with an underscore"
        );
        report.add(i, "PublicUnderscore", message);
    }
    if is_camel_caps(name.trim_start_matches('_'), false) {
        return;
    }
    let (code, subject) = match visibility {
        Some(visibility) => ("ScopeNotCamelCaps", format!("{visibility} method")),
        None => ("NotCamelCaps", "Method".to_string()),
    };
    let message = format!("{subject} name \"{full_name}\" is not in camel caps format");
    report.add(i, code, message);
}

/// The last token before end in its statement that matches.
pub fn prev_in_statement(
    f: &PhpcsFile,
    end: usize,
    matches: impl Fn(usize) -> bool,
) -> Option<usize> {
    let mut i = end;
    while i > 0 {
        i -= 1;
        if matches(i) {
            return Some(i);
        }
        let scope = f.scopes().scopes[i];
        if scope.closer == Some(i)
            && let Some(open) = scope.opener
        {
            i = open;
        } else if f.is_any(i, &[b"]", b"}", b")"]) {
            i = f.partner(i).filter(|&open| open < i).unwrap_or(i);
        } else if f.is(i, b";") {
            return None;
        }
    }
    None
}

/// The keyword of the "(", also that of an arrow function, anonymous class or
/// construct like "isset" and "exit".
pub fn paren_owner(f: &PhpcsFile, open: usize) -> Option<usize> {
    const CONSTRUCTS: &[&[u8]] = &[b"fn", b"array", b"list", b"isset", b"empty", b"unset"];
    f.scopes().paren_owner(open).or_else(|| {
        let prev = f.prev_effective(open)?;
        let is_new_class =
            f.is_keyword(prev, b"class") && f.is_keyword(f.prev_effective(prev), b"new");
        let is_owner = f.is_any_keyword(prev, CONSTRUCTS) || is_new_class || is_exit(f, prev);
        is_owner.then_some(prev)
    })
}

/// The token at i is "exit", "die" or "eval", which the lexer takes for names.
fn is_exit(f: &PhpcsFile, i: usize) -> bool {
    let before = f.prev_effective(i);
    let name = f.orig(i);
    let exit = name.strip_prefix(b"\\").unwrap_or(name);
    let is_word = exit.eq_ignore_ascii_case(b"exit")
        || exit.eq_ignore_ascii_case(b"die")
        || name.eq_ignore_ascii_case(b"eval");
    f.kind(i) == Kind::Ident
        && is_word
        && !f.is_member_access(before)
        && !f.is_any_keyword(before, &[b"function", b"const"])
}

/// The "(" around the token at i, innermost first.
pub fn parens(f: &PhpcsFile, i: usize) -> impl Iterator<Item = usize> + '_ {
    let scopes = f.scopes();
    std::iter::successors(scopes.paren(i), |&open| scopes.paren(open))
}

pub fn is_comparison(f: &PhpcsFile, i: usize) -> bool {
    const OPERATORS: &[&[u8]] = &[
        b"==", b"!=", b"<>", b"===", b"!==", b"<=", b">=", b"<", b">", b"<=>",
    ];
    f.is_any(i, OPERATORS)
}

pub fn is_arithmetic(f: &PhpcsFile, i: usize) -> bool {
    f.is_any(i, &[b"+", b"-", b"*", b"/", b"%", b"**"])
}

/// The token at i is "true", "false" or "null", also with a "\".
pub fn is_literal_constant(f: &PhpcsFile, i: usize) -> bool {
    let name = f.orig(i).strip_prefix(b"\\").unwrap_or(f.orig(i));
    f.kind(i) == Kind::Ident
        && [&b"true"[..], b"false", b"null"]
            .iter()
            .any(|word| name.eq_ignore_ascii_case(word))
}

/// The source text of the tokens, for a message.
pub fn joined(f: &PhpcsFile, tokens: std::ops::Range<usize>) -> String {
    let content: Vec<&[u8]> = tokens.map(|i| f.content(i)).collect();
    String::from_utf8_lossy(&content.concat()).into_owned()
}

/// PHP's ucfirst.
pub fn capitalized(v: &str) -> String {
    let mut v = v.to_string();
    if let Some(first) = v.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    v
}

/// "foo_bar" -> "Foo_Bar", as PEAR names classes and packages.
pub fn pear_name(v: &str) -> String {
    let mut words = v.split('_');
    let first = capitalized(words.next().unwrap_or_default());
    let others = words.filter(|word| !word.is_empty()).map(capitalized);
    let name: Vec<String> = std::iter::once(first).chain(others).collect();
    name.join("_").trim_matches('_').to_string()
}

/// The name of the file with its extension.
pub fn file_name(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}
