use crate::calls::{
    arguments, clear_space_next_to, find_call, ident, is_constant_string, punct, space,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Turns "intval($a)" and its family into casts like "(int) $a".
pub struct ModernizeTypesCasting;

impl Fixer for ModernizeTypesCasting {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\CastNotation\ModernizeTypesCastingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}CastNotation/ModernizeTypesCastingFixer.php")
    }

    fn priority(&self) -> i32 {
        31
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        let x = s.index();
        CASTS.iter().any(|(name, _)| x.has_word(name))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        for (function, cast) in CASTS {
            let mut from = 0;
            while let Some(call) = find_call(s, function, from, s.len()) {
                let Some(close) = call.close else {
                    break;
                };
                from = call.open;
                if arguments(s, call.open, close).len() != 1 {
                    continue;
                }
                replace_call(s, call.name, call.open, close, cast);
                changed = true;
                // the argument can hold calls too
                from = call.name;
            }
        }
        changed
    }
}

const CASTS: &[(&[u8], &[u8])] = &[
    (b"intval", b"int"),
    (b"floatval", b"float"),
    (b"doubleval", b"float"),
    (b"strval", b"string"),
    (b"boolval", b"bool"),
];

fn replace_call(s: &mut Stream, name: usize, open: usize, close: usize, cast: &[u8]) {
    let mut argument_end = close;
    if let Some(comma) = s
        .prev_meaningful(close)
        .filter(|&p| s.is_punct(Some(p), b","))
    {
        clear_space_next_to(s, comma, true);
        s.clear(comma);
        argument_end = comma;
    }
    let is_single = {
        let mut argument = s.tokens()[open + 1..argument_end]
            .iter()
            .filter(|t| t.kind != Kind::Whitespace);
        let first = argument.next();
        argument.next().is_none()
            && first.is_none_or(|t| t.kind != Kind::String || is_constant_string(t))
    };
    let is_operand = s.is_any_punct(s.next_meaningful(close), &[b"[", b"{", b"**"]);
    if let Some(slash) = s
        .prev_meaningful(name)
        .filter(|&p| s.is_punct(Some(p), b"\\"))
    {
        clear_space_next_to(s, slash, true);
        s.clear(slash);
    }
    if is_single {
        clear_space_next_to(s, close, false);
        s.clear(close);
        clear_space_next_to(s, open, false);
        clear_space_next_to(s, open, true);
        s.clear(open);
    } else {
        clear_space_next_to(s, name, true);
    }
    let mut tokens = vec![punct(b"("), ident(cast), punct(b")"), space()];
    if is_operand {
        s.insert_at(close, punct(b")"));
        tokens.insert(0, punct(b"("));
    }
    s.replace_range(name, name, tokens);
}
