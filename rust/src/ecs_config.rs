//! The config that `ecs dump-config` writes: paths, rules with their options and
//! skips, read as blink reads it with --ecs-config.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::config::DEPRECATED;
use crate::fixer::Fixer;
use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::CodingError;
use crate::rules;
use crate::skip::PathMatcher;
use crate::stream::{DEFAULT_INDENT, Stream};

pub const DEFAULT_EXTENSION: &str = "php";

pub struct EcsConfig {
    pub paths: Vec<PathBuf>,
    /// Extensions of the files checked in directories, without the dot.
    pub extensions: Vec<String>,
    /// One indentation level.
    pub indent: &'static str,
    /// Paths and patterns no rule runs on.
    pub skip: Vec<String>,
    pub fixers: Vec<Box<dyn Fixer>>,
    /// Rule classes that ecs-rust has no rule for.
    pub unsupported: Vec<String>,
    /// "Class: option" for each option that ecs-rust does not have.
    pub ignored_options: Vec<String>,
}

/// Checker pairs that undo each other: ECS refuses a config with both.
const CONFLICTING: &[[&str; 2]] = &[
    [
        r"Symplify\CodingStandard\Fixer\Spacing\StandaloneLineConstructorParamFixer",
        r"Symplify\CodingStandard\Fixer\Spacing\StandaloneLinePromotedPropertyFixer",
    ],
    [
        r"SlevomatCodingStandard\Sniffs\ControlStructures\DisallowYodaComparisonSniff",
        r"PhpCsFixer\Fixer\ControlStructure\YodaStyleFixer",
    ],
    [
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\LowerCaseConstantSniff",
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\UpperCaseConstantSniff",
    ],
    [
        r"PhpCsFixer\Fixer\Casing\ConstantCaseFixer",
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\UpperCaseConstantSniff",
    ],
    [
        r"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff",
        r"PhpCsFixer\Fixer\LanguageConstruct\DeclareEqualNormalizeFixer",
    ],
    [
        r"SlevomatCodingStandard\Sniffs\TypeHints\DeclareStrictTypesSniff",
        r"PhpCsFixer\Fixer\PhpTag\BlankLineAfterOpeningTagFixer",
    ],
    [
        r"PHP_CodeSniffer\Standards\PSR12\Sniffs\Files\FileHeaderSniff",
        r"PhpCsFixer\Fixer\Phpdoc\NoBlankLinesAfterPhpdocFixer",
    ],
    [
        r"PHP_CodeSniffer\Standards\PSR2\Sniffs\Files\EndFileNewlineSniff",
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\EndFileNoNewlineSniff",
    ],
    [
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\EndFileNewlineSniff",
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Files\EndFileNoNewlineSniff",
    ],
    [
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowTabIndentSniff",
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\DisallowSpaceIndentSniff",
    ],
];

pub fn read(json: &str) -> Result<EcsConfig, String> {
    from_value(&Value::parse(json)?)
}

pub fn from_value(root: &Value) -> Result<EcsConfig, String> {
    let strings = |key: &str| -> Vec<String> {
        root.get(key)
            .and_then(Value::as_strings)
            .map(|items| items.into_iter().map(String::from).collect())
            .unwrap_or_default()
    };
    let mut extensions = strings("extensions");
    if extensions.is_empty() {
        extensions.push(DEFAULT_EXTENSION.to_string());
    }
    let indent = match root.get("indent").and_then(Value::as_str) {
        None | Some("") | Some("    ") => DEFAULT_INDENT,
        Some("  ") => "  ",
        Some("\t") => "\t",
        Some(indent) => {
            return Err(format!(
                "unsupported indent {indent:?}; use four spaces, two spaces or a tab"
            ));
        }
    };
    let rules: Vec<(String, Value)> = root
        .get("rules")
        .and_then(Value::as_array)
        .unwrap_or_default()
        .iter()
        .filter_map(|rule| {
            let class = rule.get("class")?.as_str()?.to_string();
            Some((class, rule.get("config").cloned().unwrap_or(Value::Null)))
        })
        .collect();

    // a class with no paths is skipped everywhere, one with paths only on them;
    // "FooSniff.Code" skips only that code of the sniff
    let mut skipped_classes = Vec::new();
    let mut class_skips: Vec<(String, Vec<String>)> = Vec::new();
    let mut skip = Vec::new();
    for entry in root
        .get("skips")
        .and_then(Value::as_array)
        .unwrap_or_default()
    {
        let class = entry
            .get("class")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let path = entry
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let paths = entry.get("paths").and_then(Value::as_strings);
        let mut patterns: Vec<String> = Vec::new();
        if !path.is_empty() {
            patterns.push(path.to_string());
        }
        patterns.extend(paths.iter().flatten().map(|p| p.to_string()));
        if class.is_empty() {
            skip.extend(patterns);
        } else if path.is_empty() && paths.is_none() {
            skipped_classes.push(class.to_string());
        } else {
            match class_skips.iter_mut().find(|(c, _)| c == class) {
                Some((_, existing)) => existing.extend(patterns),
                None => class_skips.push((class.to_string(), patterns)),
            }
        }
    }

    let active = |class: &str| {
        rules.iter().any(|(c, _)| c == class) && !skipped_classes.iter().any(|c| c == class)
    };
    if let Some([a, b]) = CONFLICTING.iter().find(|[a, b]| active(a) && active(b)) {
        return Err(format!(
            "checkers \"{a}\" and \"{b}\" mutually exclude each other; use only one of them or exclude the unwanted one with ->withSkip(...)"
        ));
    }

    let all = rules::all();
    let mut unused: Vec<Option<Box<dyn Fixer>>> = rules::all().into_iter().map(Some).collect();
    let mut unsupported = Vec::new();
    let mut ignored_options = Vec::new();
    let mut resolved: Vec<Resolved> = Vec::new();
    for (place_in_config, (class, options)) in rules.iter().enumerate() {
        if skipped_classes.contains(class) {
            continue;
        }
        let deprecated = DEPRECATED.iter().find(|d| d.0 == class);
        let successor = deprecated.map_or(class.as_str(), |d| d.1);
        let Some(index) = all.iter().position(|f| f.name() == successor) else {
            unsupported.push(class.clone());
            continue;
        };
        let name = all[index].name();
        let configured = deprecated.and_then(|d| d.2);
        // a deprecated class configured its own way runs beside its successor
        let key = if configured.is_some() {
            class.clone()
        } else {
            name.to_string()
        };
        if let Some(entry) = resolved.iter_mut().find(|r| r.key == key) {
            if !entry.classes.contains(class) {
                entry.classes.push(class.clone());
            }
            entry.places.push(place_in_config);
            continue;
        }
        let fixer = match configured {
            Some(make) => {
                let (fixer, unread) = options.unread_keys(make);
                ignored_options.extend(unread.iter().map(|key| format!("{class}: {key}")));
                fixer
            }
            None => {
                let configured = (!options.is_empty()).then(|| {
                    let (fixer, mut unread) = options.unread_keys(|o| all[index].with_config(o));
                    if fixer.is_none() && unread.is_empty() {
                        unread = options.keys();
                    }
                    ignored_options.extend(unread.iter().map(|key| format!("{class}: {key}")));
                    fixer
                });
                match configured.flatten() {
                    Some(fixer) => fixer,
                    None => unused[index]
                        .take()
                        .unwrap_or_else(|| rules::all().swap_remove(index)),
                }
            }
        };
        resolved.push(Resolved {
            key,
            fixer,
            name,
            places: vec![place_in_config],
            classes: vec![class.clone()],
        });
    }

    let mut runs: Vec<(usize, Arc<dyn Fixer>)> = Vec::new();
    for Resolved {
        fixer,
        name,
        places,
        classes,
        ..
    } in resolved
    {
        // skipped on a path only when every class configured for it is
        let groups: Option<Vec<PathMatcher>> = classes
            .iter()
            .map(|class| {
                let (_, patterns) = class_skips.iter().find(|(c, _)| c == class)?;
                Some(PathMatcher::new(patterns))
            })
            .collect();
        let mut codes: Vec<(String, Option<PathMatcher>)> = Vec::new();
        for code in &skipped_classes {
            if is_code_of(code, &classes) {
                codes.push((code.clone(), None));
            }
        }
        for (code, patterns) in &class_skips {
            if is_code_of(code, &classes) {
                codes.push((code.clone(), Some(PathMatcher::new(patterns))));
            }
        }
        // a sniff that fixes does not know the codes of its fixes
        if !fixer.is_report_only() {
            ignored_options.extend(codes.drain(..).filter_map(|(code, _)| {
                let (class, code) = code.split_once('.')?;
                Some(format!("{class}: withSkip(.{code})"))
            }));
        }
        let fixer: Arc<dyn Fixer> = if groups.is_some() || !codes.is_empty() {
            Arc::new(SkippedOn {
                fixer,
                groups,
                codes,
            })
        } else {
            Arc::from(fixer)
        };
        // ECS runs a fixer each time its config lists it
        let repeats = if is_sniff(name) || fixer.is_report_only() {
            &places[..1]
        } else {
            &places[..]
        };
        for &place in repeats {
            runs.push((place, Arc::clone(&fixer)));
        }
    }
    // by priority; within one, in the order ECS lists them, which is the order
    // it runs them in
    runs.sort_by_key(|(place, fixer)| (std::cmp::Reverse(fixer.priority()), *place));
    runs.dedup_by(|a, b| Arc::ptr_eq(&a.1, &b.1));
    let fixers = runs
        .into_iter()
        .map(|(_, fixer)| Box::new(fixer) as Box<dyn Fixer>)
        .collect();

    unsupported.sort();
    unsupported.dedup();
    ignored_options.sort();
    ignored_options.dedup();
    Ok(EcsConfig {
        paths: strings("paths").iter().map(PathBuf::from).collect(),
        extensions,
        indent,
        skip,
        fixers,
        unsupported,
        ignored_options,
    })
}

/// A rule of the config: the class or successor it is kept under and the
/// classes configured for it.
struct Resolved {
    key: String,
    fixer: Box<dyn Fixer>,
    name: &'static str,
    /// Where the config lists it, first to last.
    places: Vec<usize>,
    classes: Vec<String>,
}

fn is_sniff(name: &str) -> bool {
    !name.ends_with("Fixer")
}

/// The skipped name is "Class.Code" of one of the classes.
fn is_code_of(skipped: &str, classes: &[String]) -> bool {
    skipped
        .split_once('.')
        .is_some_and(|(class, _)| classes.iter().any(|c| c == class))
}

impl Fixer for Arc<dyn Fixer> {
    fn name(&self) -> &'static str {
        (**self).name()
    }

    fn source_url(&self) -> String {
        (**self).source_url()
    }

    fn priority(&self) -> i32 {
        (**self).priority()
    }

    fn is_risky(&self) -> bool {
        (**self).is_risky()
    }

    fn is_opposite(&self) -> bool {
        (**self).is_opposite()
    }

    fn is_report_only(&self) -> bool {
        (**self).is_report_only()
    }

    fn reports_on(&self, path: &Path) -> bool {
        (**self).reports_on(path)
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        (**self).with_config(options)
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        (**self).errors(f, path)
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        (**self).is_candidate(s)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        (**self).fix(s)
    }
}

/// A rule that does nothing on the paths its classes are skipped on, and does
/// not report the skipped codes.
struct SkippedOn {
    fixer: Box<dyn Fixer>,
    groups: Option<Vec<PathMatcher>>,
    /// "Class.Code" with the paths it is skipped on, None for everywhere.
    codes: Vec<(String, Option<PathMatcher>)>,
}

impl SkippedOn {
    fn skips(&self, path: &Path) -> bool {
        self.groups
            .as_ref()
            .is_some_and(|groups| groups.iter().all(|g| g.matches(path)))
    }

    fn skips_code(&self, code: &str, path: &Path) -> bool {
        self.codes.iter().any(|(skipped, paths)| {
            skipped == code && paths.as_ref().is_none_or(|paths| paths.matches(path))
        })
    }
}

impl Fixer for SkippedOn {
    fn name(&self) -> &'static str {
        self.fixer.name()
    }

    fn source_url(&self) -> String {
        self.fixer.source_url()
    }

    fn priority(&self) -> i32 {
        self.fixer.priority()
    }

    fn is_risky(&self) -> bool {
        self.fixer.is_risky()
    }

    fn is_opposite(&self) -> bool {
        self.fixer.is_opposite()
    }

    fn is_report_only(&self) -> bool {
        self.fixer.is_report_only()
    }

    fn reports_on(&self, path: &Path) -> bool {
        !self.skips(path) && self.fixer.reports_on(path)
    }

    fn errors(&self, f: &PhpcsFile, path: &Path) -> Vec<CodingError> {
        let mut errors = self.fixer.errors(f, path);
        errors.retain(|error| !self.skips_code(&error.checker, path));
        errors
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        self.fixer.is_candidate(s)
    }

    fn fix(&self, s: &mut Stream) -> bool {
        if s.path.as_deref().is_some_and(|path| self.skips(path)) {
            return false;
        }
        self.fixer.fix(s)
    }
}
