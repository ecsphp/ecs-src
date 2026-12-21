//! A rule run with the options of an ECS config: it keeps the name, priority
//! and kind of the rule and fixes with the options.

use crate::fixer::Fixer;
use crate::stream::Stream;

pub struct WithOptions<T, O> {
    pub rule: T,
    pub options: O,
    pub fix: fn(&O, &mut Stream) -> bool,
}

impl<T: Fixer, O: Send + Sync> Fixer for WithOptions<T, O> {
    fn name(&self) -> &'static str {
        self.rule.name()
    }

    fn source_url(&self) -> String {
        self.rule.source_url()
    }

    fn priority(&self) -> i32 {
        self.rule.priority()
    }

    fn is_risky(&self) -> bool {
        self.rule.is_risky()
    }

    fn is_opposite(&self) -> bool {
        self.rule.is_opposite()
    }

    // is_candidate stays true: the rule's own may depend on options it lacks here
    fn fix(&self, s: &mut Stream) -> bool {
        (self.fix)(&self.options, s)
    }
}

/// The rule with the options, boxed.
pub fn with_options<T: Fixer + 'static, O: Send + Sync + 'static>(
    rule: T,
    options: O,
    fix: fn(&O, &mut Stream) -> bool,
) -> Option<Box<dyn Fixer>> {
    Some(Box::new(WithOptions { rule, options, fix }))
}
