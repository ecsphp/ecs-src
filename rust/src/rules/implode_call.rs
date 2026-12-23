use crate::calls::{arguments, called_as, is_constant_string, is_global_call, punct, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Passes the separator of implode() first.
pub struct ImplodeCall;

impl Fixer for ImplodeCall {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\FunctionNotation\ImplodeCallFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}FunctionNotation/ImplodeCallFixer.php")
    }

    fn priority(&self) -> i32 {
        37
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"implode")
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let calls = called_as(s, b"implode");
        let mut original: Option<Vec<Token>> = None;
        let mut changed = false;
        for i in calls.into_iter().rev() {
            if !is_global_call(s, i) {
                continue;
            }
            let arguments = argument_ends(s, i);
            if let [(start, _)] = arguments[..] {
                original.get_or_insert_with(|| s.tokens().to_vec());
                let separator = Token::new(Kind::String, b"''");
                s.insert_slice_at(start, vec![separator, punct(b","), space()]);
                changed = true;
            }
            let [(start, end), (separator, separator_end)] = arguments[..] else {
                continue;
            };
            // blink moves only the first token of "',' . $a"
            if is_constant_string(s.at(start))
                || !is_constant_string(s.at(separator))
                || separator != separator_end
            {
                continue;
            }
            let pieces = s.tokens()[start..=end].to_vec();
            if pieces.iter().any(|t| t.value.is_empty()) {
                // PHP-CS-Fixer fails on nested calls, and ECS skips the file
                if let Some(original) = original {
                    let path = s.path.take();
                    let indent = s.indent();
                    *s = Stream::new(original);
                    s.path = path;
                    s.set_indent(indent);
                }
                return false;
            }
            original.get_or_insert_with(|| s.tokens().to_vec());
            let moved = s.at(separator).clone();
            for j in start..=end {
                s.clear(j);
            }
            s.clear(separator);
            s.insert_slice_at(separator, pieces);
            s.insert_at(start, moved);
            changed = true;
        }
        changed
    }
}

/// First and last token of each argument, without the space around it.
fn argument_ends(s: &Stream, name: usize) -> Vec<(usize, usize)> {
    let open = s.next_meaningful(name);
    let Some((open, close)) = open.and_then(|open| Some((open, s.match_forward(open)?))) else {
        return Vec::new();
    };
    arguments(s, open, close)
        .into_iter()
        .filter_map(|(start, end)| {
            Some((s.next_meaningful(start - 1)?, s.prev_meaningful(end + 1)?))
        })
        .collect()
}
