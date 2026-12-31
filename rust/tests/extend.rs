//! Custom rules run next to the built-in ones.

use std::panic::catch_unwind;

use ecs_rust::extend::{Fixer, Stream, Value, register};
use ecs_rust::runner::fix_source;
use ecs_rust::{ecs_config, rules};

#[derive(Default)]
struct Rename(String);

impl Fixer for Rename {
    fn name(&self) -> &'static str {
        r"Acme\RenameFixer"
    }

    fn source_url(&self) -> String {
        String::new()
    }

    fn priority(&self) -> i32 {
        1000
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        Some(Box::new(Rename(options.get("to")?.as_str()?.to_string())))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let found: Vec<_> = (0..s.len()).filter(|&i| s.at(i).value == b"a").collect();
        for &i in &found {
            s.set_value(i, self.0.as_bytes());
        }
        !found.is_empty()
    }
}

#[test]
fn custom_rule() {
    register(Rename::class);
    assert!(rules::all().iter().any(|f| f.name() == r"Acme\RenameFixer"));

    let config = r#"{"rules": [
        {"class": "PhpCsFixer\\Fixer\\Casing\\ConstantCaseFixer", "config": {}},
        {"class": "Acme\\RenameFixer", "config": {"to": "c"}}
    ]}"#;
    let config = ecs_config::read(config).unwrap();
    assert!(config.unsupported.is_empty() && config.ignored_options.is_empty());
    // the higher priority runs first
    assert_eq!(config.fixers[0].name(), r"Acme\RenameFixer");
    let (code, _) = fix_source(&config.fixers, b"<?php a(NULL);");
    assert_eq!(code, b"<?php c(null);");

    let again = catch_unwind(|| register(Rename::class));
    assert!(again.is_err());
    // the failed call leaves the rules usable
    assert!(!rules::all().is_empty());
}
