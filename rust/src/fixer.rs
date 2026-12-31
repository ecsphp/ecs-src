use std::path::Path;

use crate::json::Value;
use crate::phpcs_file::PhpcsFile;
use crate::phpcs_report::CodingError;
use crate::stream::Stream;

pub const SOURCE_BASE: &str = "https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/";

pub const SYMPLIFY_SOURCE_BASE: &str =
    "https://github.com/ecsphp/ecs-src/blob/main/packages/coding-standard/src/Fixer/";

pub const PHPCS_SOURCE_BASE: &str =
    "https://github.com/PHPCSStandards/PHP_CodeSniffer/blob/4.x/src/";

pub const SLEVOMAT_SOURCE_BASE: &str =
    "https://github.com/slevomat/coding-standard/blob/master/SlevomatCodingStandard/";

/// Inspects a token stream and mutates it in place, mirroring a PHP-CS-Fixer fixer.
/// A sniff that fixes does not report what is left; one that only reports is a
/// `ReportOnly`.
pub trait Fixer: Send + Sync {
    /// Checker identifier (the PHP-CS-Fixer FQCN) shown in reports.
    fn name(&self) -> &'static str;
    /// Link to the original rule.
    fn source_url(&self) -> String;
    /// PHP-CS-Fixer's getPriority(): higher runs first.
    fn priority(&self) -> i32;
    /// The rule can change what the code does, so it only runs when a config lists it.
    fn is_risky(&self) -> bool {
        false
    }
    /// The rule goes against the default ones, so it only runs when a config lists it.
    fn is_opposite(&self) -> bool {
        false
    }
    /// The rule fixes nothing, so it only runs when a config lists it.
    fn is_report_only(&self) -> bool {
        false
    }
    /// The rule reports what has to be fixed by hand.
    fn reports(&self) -> bool {
        self.is_report_only()
    }
    /// The rule can report something in the file at path, so it needs the file
    /// parsed.
    fn reports_on(&self, _: &Path) -> bool {
        true
    }
    /// The rule with the options of an ECS config, None when it takes none of
    /// them, so it runs with its defaults.
    fn with_config(&self, _: &Value) -> Option<Box<dyn Fixer>> {
        None
    }
    /// What has to be fixed by hand in the file, after the sniffs fixed it.
    fn errors(&self, _: &PhpcsFile, _: &Path) -> Vec<CodingError> {
        Vec::new()
    }
    /// The file may concern the rule, like PHP-CS-Fixer's isCandidate: false
    /// only when the rule would change nothing, so apply() skips fix().
    fn is_candidate(&self, _: &Stream) -> bool {
        true
    }
    /// Mutates the stream and reports whether it changed anything.
    fn fix(&self, s: &mut Stream) -> bool;
    /// Lists the rule in ECSConfig::with_rules(), like MyFixer::class in ecs.php.
    fn class() -> Box<dyn Fixer>
    where
        Self: Default + Sized + 'static,
    {
        Box::new(Self::default())
    }
}

/// Runs fixers in the given order and returns the names of those that changed
/// the stream.
pub fn apply(fixers: &[Box<dyn Fixer>], s: &mut Stream) -> Vec<&'static str> {
    apply_some(fixers, s, |_| true)
}

/// Like apply(), with only the fixers that keep accepts.
pub fn apply_some(
    fixers: &[Box<dyn Fixer>],
    s: &mut Stream,
    keep: fn(&dyn Fixer) -> bool,
) -> Vec<&'static str> {
    let mut applied = Vec::new();
    for f in fixers.iter().filter(|f| keep(f.as_ref())) {
        // a deprecated name configured beside its successor runs as a second
        // instance of the same rule, which is listed once
        if f.is_candidate(s) && f.fix(s) && !applied.contains(&f.name()) {
            applied.push(f.name());
        }
        s.clear_empty_tokens();
    }
    applied
}
