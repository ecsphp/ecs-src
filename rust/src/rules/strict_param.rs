use crate::calls::{arguments, called, is_global_call, is_spread};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;

/// Makes functions like in_array() compare strictly: "in_array($a, $b, true)".
pub struct StrictParam;

impl Fixer for StrictParam {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Strict\StrictParamFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Strict/StrictParamFixer.php")
    }

    fn priority(&self) -> i32 {
        31
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let calls = called(s, |name| {
            FUNCTIONS
                .iter()
                .any(|(function, ..)| name.eq_ignore_ascii_case(function))
        });
        for i in calls.into_iter().rev() {
            let name = s.at(i).value.to_ascii_lowercase();
            let Some((_, required, optional)) =
                FUNCTIONS.iter().find(|(function, ..)| *function == name)
            else {
                continue;
            };
            if !is_global_call(s, i) {
                continue;
            }
            let Some((count, close)) = positional_arguments(s, i) else {
                continue;
            };
            if count < *required || count >= required + optional.len() {
                continue;
            }
            let Some(last) = s.prev_meaningful(close) else {
                continue;
            };
            let missing = optional[count - required..].join(", ");
            let added = if s.is_punct(Some(last), b",") {
                format!("{missing},")
            } else {
                format!(", {missing}")
            };
            let lexed = Stream::from_source(format!("<?php {added}").as_bytes());
            // the space is there for "(1, 2,)" only
            let start = if added.starts_with(',') { 2 } else { 1 };
            s.insert_slice_at(last + 1, lexed.tokens()[start..].to_vec());
            changed = true;
        }
        changed
    }
}

/// Functions with the number of arguments before those that get added.
const FUNCTIONS: &[(&[u8], usize, &[&str])] = &[
    (b"array_keys", 2, &["true"]),
    (b"array_search", 2, &["true"]),
    (b"base64_decode", 1, &["true"]),
    (b"in_array", 2, &["true"]),
    (b"mb_detect_encoding", 1, &["mb_detect_order()", "true"]),
];

/// The number of arguments and the ")", unless one is named or spread: PHP
/// allows no other argument after that.
fn positional_arguments(s: &Stream, name: usize) -> Option<(usize, usize)> {
    let open = s.next_meaningful(name)?;
    let close = s.match_forward(open)?;
    let arguments = arguments(s, open, close);
    let is_positional = arguments.iter().all(|&(start, _)| {
        s.next_meaningful(start - 1).is_some_and(|first| {
            let colon = s.next_meaningful(first);
            !is_spread(s, first) && !colon.is_some_and(|n| s.is_named_argument_colon(n))
        })
    });
    is_positional.then_some((arguments.len(), close))
}
