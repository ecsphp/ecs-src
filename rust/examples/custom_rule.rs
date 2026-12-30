//! ecs-rust with one custom rule. Point ECS at the built binary with ECS_BLINK_BIN or withBlinkBinary() in ecs.php.

use std::process::ExitCode;

use ecs_rust::extend::{ECSConfig, Fixer, Kind, Stream, Value};

fn main() -> ExitCode {
    ECSConfig::configure()
        .with_rules([RenameFunction::class])
        .run()
}

/// Renames calls of global functions, configured as
/// {"functions": {"sizeof": "count"}}. It ignores "use function" imports.
#[derive(Default)]
struct RenameFunction {
    /// The old names in lower case, with the new ones
    functions: Vec<(String, String)>,
}

impl Fixer for RenameFunction {
    /// The PHP class in ecs.php
    fn name(&self) -> &'static str {
        r"Acme\CodingStandard\Fixer\RenameFunctionFixer"
    }

    fn source_url(&self) -> String {
        "https://example.com/acme/coding-standard/src/Fixer/RenameFunctionFixer.php".to_string()
    }

    /// The getPriority() of the PHP class
    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let Some(Value::Object(functions)) = options.get("functions") else {
            return None;
        };
        let functions = functions
            .iter()
            .filter_map(|(from, to)| Some((from.to_ascii_lowercase(), to.as_str()?.to_string())))
            .collect();
        Some(Box::new(RenameFunction { functions }))
    }

    /// Runs on many files at once, so it keeps no state.
    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for i in 0..s.len() {
            if s.kind(i) != Kind::Ident || !is_global_function_call(s, i) {
                continue;
            }
            let name = &s.at(i).value;
            let new = self
                .functions
                .iter()
                .find(|(from, _)| name.eq_ignore_ascii_case(from.as_bytes()));
            if let Some((_, to)) = new {
                s.set_value(i, to.as_bytes());
                changed = true;
            }
        }
        changed
    }
}

/// False for methods, namespaced functions, attributes and declarations.
fn is_global_function_call(s: &Stream, i: usize) -> bool {
    if !s.is_punct(s.next_meaningful(i), b"(") {
        return false;
    }
    let Some(prev) = s.prev_meaningful(i) else {
        return true;
    };
    if s.is_punct(Some(prev), b"\\") {
        return s
            .prev_meaningful(prev)
            .is_none_or(|p| s.kind(p) != Kind::Ident);
    }
    if s.is_punct(Some(prev), b"&") {
        return !s.is_keyword(s.prev_meaningful(prev), b"function");
    }
    s.kind(prev) != Kind::AttributeStart
        && !s.is_any_punct(Some(prev), &[b"->", b"?->", b"::"])
        && !s.is_any_keyword(Some(prev), &[b"function", b"new", b"const"])
}
