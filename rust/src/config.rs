//! The rules to run: those of a config file like {"rules": ["..."]}, which is the
//! format of blink too, or all that are neither risky, nor the opposite of another, nor
//! just report.

use crate::fixer::Fixer;
use crate::json::Value;
use crate::rules::{self, BeforeColon, ColonSpace, OffsetSpacing, SpacesAroundOffset};

/// The rules that run without a config file.
pub fn default_fixers() -> Vec<Box<dyn Fixer>> {
    rules::all()
        .into_iter()
        .filter(|f| !f.is_risky() && !f.is_opposite() && !f.is_report_only())
        .collect()
}

/// The rules that the config lists, in the order they run. A deprecated name runs
/// as its successor: as the same fixer when it has the same options, else as one
/// more fixer configured the way the deprecated one is.
pub fn fixers(json: &str) -> Result<Vec<Box<dyn Fixer>>, String> {
    let names = rule_names(json)?;
    let all = rules::all();
    if let Some(unknown) = names.iter().find(|name| {
        !all.iter().any(|f| f.name() == name.as_str())
            && !DEPRECATED.iter().any(|d| d.0 == name.as_str())
    }) {
        return Err(format!("unknown rule \"{unknown}\""));
    }
    let listed: Vec<_> = DEPRECATED
        .iter()
        .filter(|d| names.iter().any(|name| name == d.0))
        .collect();
    let mut fixers = Vec::new();
    for f in all {
        let configured = listed
            .iter()
            .filter(|d| d.1 == f.name())
            .filter_map(|d| d.2);
        let configured: Vec<_> = configured.map(|make| make(&Value::Null)).collect();
        let same = listed.iter().any(|d| d.1 == f.name() && d.2.is_none());
        if same || names.iter().any(|name| name == f.name()) {
            fixers.push(f);
        }
        fixers.extend(configured);
    }
    Ok(fixers)
}

/// The successor of a deprecated fixer, configured as the options of the
/// deprecated one configure it.
pub type Configured = fn(&Value) -> Box<dyn Fixer>;

/// The deprecated PHP-CS-Fixer fixers: name, successor, and the successor
/// configured as the deprecated one when its options differ.
pub const DEPRECATED: &[(&str, &str, Option<Configured>)] = &[
    (
        r"PhpCsFixer\Fixer\ControlStructure\NoUnneededCurlyBracesFixer",
        r"PhpCsFixer\Fixer\ControlStructure\NoUnneededBracesFixer",
        None,
    ),
    (
        r"PhpCsFixer\Fixer\Basic\CurlyBracesPositionFixer",
        r"PhpCsFixer\Fixer\Basic\BracesPositionFixer",
        None,
    ),
    (
        r"PhpCsFixer\Fixer\Operator\NewWithBracesFixer",
        r"PhpCsFixer\Fixer\Operator\NewWithParenthesesFixer",
        None,
    ),
    (
        r"PhpCsFixer\Fixer\Whitespace\CompactNullableTypehintFixer",
        r"PhpCsFixer\Fixer\Whitespace\CompactNullableTypeDeclarationFixer",
        None,
    ),
    (
        r"PhpCsFixer\Fixer\Whitespace\NoSpacesInsideParenthesisFixer",
        r"PhpCsFixer\Fixer\Whitespace\SpacesInsideParenthesesFixer",
        None,
    ),
    (
        r"PhpCsFixer\Fixer\ArrayNotation\NoTrailingCommaInSinglelineArrayFixer",
        r"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer",
        Some(|_| Box::new(rules::NoTrailingCommaInSinglelineElements(vec!["array"]))),
    ),
    (
        r"PhpCsFixer\Fixer\ControlStructure\NoTrailingCommaInListCallFixer",
        r"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer",
        Some(|_| {
            Box::new(rules::NoTrailingCommaInSinglelineElements(vec![
                "array_destructuring",
            ]))
        }),
    ),
    (
        r"PhpCsFixer\Fixer\FunctionNotation\NoTrailingCommaInSinglelineFunctionCallFixer",
        r"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer",
        Some(|_| {
            Box::new(rules::NoTrailingCommaInSinglelineElements(vec![
                "arguments",
                "array_destructuring",
            ]))
        }),
    ),
    (
        r"PhpCsFixer\Fixer\FunctionNotation\FunctionTypehintSpaceFixer",
        r"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer",
        Some(|_| Box::new(rules::TypeDeclarationSpacesInFunctions)),
    ),
    (
        r"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAfterConstructFixer",
        r"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer",
        Some(single_space_after_construct),
    ),
    (
        r"PhpCsFixer\Fixer\StringNotation\EscapeImplicitBackslashesFixer",
        r"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer",
        Some(escape_implicit_backslashes),
    ),
    (
        r"PhpCsFixer\Fixer\ControlStructure\SwitchCaseSpaceFixer",
        r"PhpCsFixer\Fixer\Whitespace\ColonSpaceFixer",
        Some(|_| {
            Box::new(ColonSpace {
                named_argument: BeforeColon::Ignore,
                return_type: BeforeColon::Ignore,
                ..ColonSpace::default()
            })
        }),
    ),
    (
        r"PhpCsFixer\Fixer\FunctionNotation\ReturnTypeDeclarationFixer",
        r"PhpCsFixer\Fixer\Whitespace\ColonSpaceFixer",
        Some(return_type_declaration),
    ),
    (
        r"PhpCsFixer\Fixer\Whitespace\NoSpacesAroundOffsetFixer",
        r"PhpCsFixer\Fixer\Whitespace\SpacesAroundOffsetFixer",
        Some(no_spaces_around_offset),
    ),
];

fn return_type_declaration(options: &Value) -> Box<dyn Fixer> {
    let space = options.get("space_before").and_then(Value::as_str);
    Box::new(ColonSpace {
        case: BeforeColon::Ignore,
        named_argument: BeforeColon::Ignore,
        return_type: if space == Some("one") {
            BeforeColon::One
        } else {
            BeforeColon::None
        },
    })
}

fn no_spaces_around_offset(options: &Value) -> Box<dyn Fixer> {
    let positions = options.get("positions").and_then(Value::as_strings);
    let spacing = |position: &str| match &positions {
        Some(positions) if !positions.contains(&position) => OffsetSpacing::Ignore,
        _ => OffsetSpacing::None,
    };
    Box::new(SpacesAroundOffset {
        inside: spacing("inside"),
        outside: spacing("outside"),
    })
}

/// The deprecated names, sorted as blink lists them.
pub fn deprecated_names() -> Vec<&'static str> {
    let mut names: Vec<_> = DEPRECATED.iter().map(|d| d.0).collect();
    names.sort_unstable();
    names
}

/// The default "constructs" of SingleSpaceAfterConstructFixer: all it knows
/// but type_colon.
const SINGLE_SPACE_AFTER_CONSTRUCTS: &[&str] = &[
    "abstract",
    "as",
    "attribute",
    "break",
    "case",
    "catch",
    "class",
    "clone",
    "comment",
    "const",
    "const_import",
    "continue",
    "do",
    "echo",
    "else",
    "elseif",
    "enum",
    "extends",
    "final",
    "finally",
    "for",
    "foreach",
    "function",
    "function_import",
    "global",
    "goto",
    "if",
    "implements",
    "include",
    "include_once",
    "instanceof",
    "insteadof",
    "interface",
    "match",
    "named_argument",
    "namespace",
    "new",
    "open_tag_with_echo",
    "php_doc",
    "php_open",
    "print",
    "private",
    "protected",
    "public",
    "readonly",
    "require",
    "require_once",
    "return",
    "static",
    "switch",
    "throw",
    "trait",
    "try",
    "use",
    "use_lambda",
    "use_trait",
    "var",
    "while",
    "yield",
    "yield_from",
];

fn strings(items: &[&str]) -> Value {
    Value::Array(items.iter().map(|s| Value::String(s.to_string())).collect())
}

fn object(entries: Vec<(&str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    )
}

/// SingleSpaceAfterConstructFixer puts a space after its "constructs" only.
fn single_space_after_construct(options: &Value) -> Box<dyn Fixer> {
    let constructs = options.get("constructs").cloned();
    let successor = rules::SingleSpaceAroundConstruct;
    let options = object(vec![
        (
            "constructs_contain_a_single_space",
            strings(&["yield_from"]),
        ),
        ("constructs_preceded_by_a_single_space", strings(&[])),
        (
            "constructs_followed_by_a_single_space",
            constructs.unwrap_or_else(|| strings(SINGLE_SPACE_AFTER_CONSTRUCTS)),
        ),
    ]);
    successor
        .with_config(&options)
        .unwrap_or_else(|| Box::new(successor))
}

/// EscapeImplicitBackslashesFixer escapes where an option is on and leaves
/// the rest alone.
fn escape_implicit_backslashes(options: &Value) -> Box<dyn Fixer> {
    let mode = |option: &str, default: bool| {
        let enabled = options.get(option).and_then(Value::as_bool);
        let mode = if enabled.unwrap_or(default) {
            "escape"
        } else {
            "ignore"
        };
        Value::String(mode.to_string())
    };
    let successor = rules::StringImplicitBackslashes::default();
    let options = object(vec![
        ("single_quoted", mode("single_quoted", false)),
        ("double_quoted", mode("double_quoted", true)),
        ("heredoc", mode("heredoc_syntax", true)),
    ]);
    successor
        .with_config(&options)
        .unwrap_or_else(|| Box::new(successor))
}

fn rule_names(json: &str) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    let rest = after(json, '{')?;
    let (key, rest) = string(rest)?;
    if key != "rules" {
        return Err(format!("\"{key}\" is not supported, only \"rules\""));
    }
    let mut rest = after(after(rest, ':')?, '[')?;
    if let Ok(end) = after(rest, ']') {
        rest = end;
    } else {
        loop {
            let (name, next) = string(rest)?;
            names.push(name);
            match after(next, ',') {
                Ok(next) => rest = next,
                Err(_) => {
                    rest = after(next, ']')?;
                    break;
                }
            }
        }
    }
    // "skip" and the like must not get lost
    if let Ok(next) = after(rest, ',') {
        let (key, _) = string(next)?;
        return Err(format!("\"{key}\" is not supported, only \"rules\""));
    }
    let rest = after(rest, '}')?.trim_start();
    if rest.is_empty() {
        Ok(names)
    } else {
        Err(format!("unexpected text after the config: {rest}"))
    }
}

fn after(json: &str, expected: char) -> Result<&str, String> {
    let json = json.trim_start();
    json.strip_prefix(expected).ok_or_else(|| {
        let found: String = json.chars().take(20).collect();
        format!("expected '{expected}' before \"{found}\"")
    })
}

/// The string that json starts with, and what is behind it.
fn string(json: &str) -> Result<(String, &str), String> {
    let rest = after(json, '"')?;
    let mut value = String::new();
    let mut chars = rest.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Ok((value, &rest[i + 1..])),
            '\\' => match chars.next() {
                Some((_, c @ ('\\' | '"' | '/'))) => value.push(c),
                _ => return Err(format!("unsupported escape after \"{value}\"")),
            },
            _ => value.push(c),
        }
    }
    Err(format!("unclosed string \"{value}\""))
}
