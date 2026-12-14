use crate::stream::Stream;

pub const SOURCE_BASE: &str = "https://github.com/PHP-CS-Fixer/PHP-CS-Fixer/blob/master/src/Fixer/";

/// Inspects a token stream and mutates it in place, mirroring a PHP-CS-Fixer fixer.
pub trait Fixer: Send + Sync {
    /// Checker identifier (the PHP-CS-Fixer FQCN) shown in reports.
    fn name(&self) -> &'static str;
    /// Link to the original rule.
    fn source_url(&self) -> String;
    /// PHP-CS-Fixer's getPriority(): higher runs first.
    fn priority(&self) -> i32;
    /// Mutates the stream and reports whether it changed anything.
    fn fix(&self, s: &mut Stream) -> bool;
}

/// Runs fixers in priority order, like ECS, and returns the names of those
/// that changed the stream.
pub fn apply(fixers: &[Box<dyn Fixer>], s: &mut Stream) -> Vec<&'static str> {
    let mut sorted: Vec<&dyn Fixer> = fixers.iter().map(|f| f.as_ref()).collect();
    sorted.sort_by_key(|f| std::cmp::Reverse(f.priority()));
    let mut applied = Vec::new();
    for f in sorted {
        if f.fix(s) && !applied.contains(&f.name()) {
            applied.push(f.name());
        }
        s.clear_empty_tokens();
    }
    applied
}
