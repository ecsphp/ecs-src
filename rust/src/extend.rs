//! Builds a binary with your own rules, see examples/custom_rule.rs:
//!
//! ```no_run
//! # use std::process::ExitCode;
//! # use ecs_rust::extend::{ECSConfig, Fixer, Stream};
//! # #[derive(Default)]
//! # struct MyFixer;
//! # impl Fixer for MyFixer {
//! #     fn name(&self) -> &'static str { "MyFixer" }
//! #     fn source_url(&self) -> String { String::new() }
//! #     fn priority(&self) -> i32 { 0 }
//! #     fn fix(&self, _: &mut Stream) -> bool { false }
//! # }
//! fn main() -> ExitCode {
//!     ECSConfig::configure()
//!         .with_rules([MyFixer::class])
//!         .run()
//! }
//! ```

use std::process::ExitCode;
use std::sync::Mutex;

pub use crate::fixer::Fixer;
pub use crate::json::Value;
pub use crate::stream::Stream;
pub use crate::token::{Kind, Token};

use crate::{cli, rules};

/// A rule, written as MyFixer::class
pub type RuleClass = fn() -> Box<dyn Fixer>;

static CUSTOM: Mutex<Vec<RuleClass>> = Mutex::new(Vec::new());

/// Reads like ECSConfig in ecs.php.
#[derive(Default)]
#[must_use = "call run()"]
pub struct ECSConfig {
    rules: Vec<RuleClass>,
}

impl ECSConfig {
    pub fn configure() -> Self {
        Self::default()
    }

    /// Makes your rules available. They run when ecs.php lists their name().
    pub fn with_rules<const N: usize>(mut self, rules: [RuleClass; N]) -> Self {
        self.rules.extend(rules);
        self
    }

    /// Runs the command line of ecs-rust. Panics when the name of a rule is taken.
    pub fn run(self) -> ExitCode {
        self.rules.into_iter().for_each(register);
        cli::main()
    }
}

/// Adds a rule without running the command line, to test it next to the
/// built-in ones. Panics when its name is taken.
pub fn register(rule: RuleClass) {
    let name = rule().name();
    assert!(
        !rules::all().iter().any(|f| f.name() == name),
        "rule \"{name}\" is already registered"
    );
    CUSTOM.lock().unwrap().push(rule);
}

pub(crate) fn custom() -> Vec<Box<dyn Fixer>> {
    CUSTOM.lock().unwrap().iter().map(|rule| rule()).collect()
}

/// The ":" before a return type or the type of an enum. The lexer makes the same
/// token of every ":".
pub fn is_type_colon(s: &Stream, i: usize) -> bool {
    rules::is_type_colon(s, i)
}

/// The "?" of a nullable type. The lexer makes the same token of every "?".
pub fn is_nullable_type(s: &Stream, i: usize) -> bool {
    rules::is_nullable_type(s, i)
}
