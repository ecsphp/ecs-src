use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::{Report, ReportOnly, text};
use crate::token::Kind;

/// Reports sizeof() and delete(), or the forbiddenFunctions of a config.
#[derive(Clone, Default)]
pub struct ForbiddenFunctionsSniff {
    pub options: Option<Forbidden>,
}

impl ReportOnly for ForbiddenFunctionsSniff {
    const NAME: &'static str =
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\ForbiddenFunctionsSniff";

    fn check(&self, f: &PhpcsFile, report: &mut Report) {
        let forbidden = self.options.clone().unwrap_or_else(defaults);
        for (i, name, other) in forbidden.calls(f) {
            let (code, message) = message(&name, other);
            report.add(i, code, message);
        }
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let forbidden = self.options.clone().unwrap_or_else(defaults);
        Some(Box::new(Self {
            options: Some(forbidden.with_config(options)),
        }))
    }
}

fn defaults() -> Forbidden {
    Forbidden {
        functions: vec![
            ("sizeof".to_string(), Some("count".to_string())),
            ("delete".to_string(), Some("unset".to_string())),
        ],
        is_warning: false,
    }
}

/// The code and the message of a forbidden call.
pub(super) fn message(name: &str, other: Option<&str>) -> (&'static str, String) {
    let message = format!("The use of function {name}() is forbidden");
    match other {
        Some(other) => (
            "FoundWithAlternative",
            format!("{message}; use {other}() instead"),
        ),
        None => ("Found", message),
    }
}

/// The names in lower case with what to use instead. ECS drops the warnings
/// of these sniffs, so a sniff that only warns reports nothing.
#[derive(Clone)]
pub struct Forbidden {
    pub functions: Vec<(String, Option<String>)>,
    pub is_warning: bool,
}

/// The names that PHP reads as a keyword of their own: they need no "(".
const KEYWORD_CALLS: &[&str] = &[
    "array",
    "die",
    "echo",
    "empty",
    "eval",
    "exit",
    "include",
    "include_once",
    "isset",
    "list",
    "print",
    "require",
    "require_once",
    "unset",
    "__halt_compiler",
];

const IGNORED: &[&[u8]] = &[
    b"function",
    b"const",
    b"public",
    b"private",
    b"protected",
    b"as",
    b"new",
    b"insteadof",
    b"implements",
];

impl Forbidden {
    pub(super) fn with_config(mut self, options: &Value) -> Self {
        if let Some(functions) = options.get("forbiddenFunctions") {
            let other = |v: &Value| match v {
                Value::Null => None,
                Value::String(v) | Value::Number(v) => Some(v.clone()),
                Value::Bool(v) => Some(v.to_string()),
                _ => Some(String::new()),
            };
            self.functions = match functions {
                Value::Object(entries) => entries
                    .iter()
                    .map(|(name, v)| (name.to_lowercase(), other(v)))
                    .collect(),
                // a PHP list: the names are its keys
                Value::Array(items) => items
                    .iter()
                    .enumerate()
                    .map(|(i, v)| (i.to_string(), other(v)))
                    .collect(),
                _ => Vec::new(),
            };
        }
        if let Some(is_error) = options.get("error").and_then(Value::as_bool) {
            self.is_warning = !is_error;
        }
        self
    }

    pub(super) fn reports(&self) -> bool {
        !self.is_warning && !self.functions.is_empty()
    }

    /// The calls with the name in lower case and what to use instead.
    pub(super) fn calls(&self, f: &PhpcsFile) -> Vec<(usize, String, Option<&str>)> {
        let mut calls = Vec::new();
        if !self.reports() {
            return calls;
        }
        for i in (0..f.len()).filter(|&i| matches!(f.kind(i), Kind::Ident | Kind::Keyword)) {
            let full = text(f, i).to_lowercase();
            let name = full.strip_prefix('\\').unwrap_or(&full);
            // the last of two equal keys counts
            let Some((_, other)) = self.functions.iter().rev().find(|(n, _)| n == name) else {
                continue;
            };
            let is_keyword_call = name.len() == full.len() && KEYWORD_CALLS.contains(&name);
            let (prev, next) = (f.prev_effective(i), f.next_effective(i + 1));
            let is_ignored =
                |at: Option<usize>| f.is_member_access(at) || f.is_any_keyword(at, IGNORED);
            if is_ignored(prev)
                || is_ignored(next)
                || (!is_keyword_call && !f.is(next, b"("))
                || f.attribute_closer(i).is_some()
            {
                continue;
            }
            calls.push((i, name.to_string(), other.as_deref()));
        }
        calls
    }
}
