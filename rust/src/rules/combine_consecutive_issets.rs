use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Merges "isset($a) && isset($b)" into "isset($a, $b)".
pub struct CombineConsecutiveIssets;

impl Fixer for CombineConsecutiveIssets {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\CombineConsecutiveIssetsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/CombineConsecutiveIssetsFixer.php")
    }

    fn priority(&self) -> i32 {
        4
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i + 1 < s.len() {
            i += 1;
            if s.is_keyword(Some(i), b"isset")
                && s.prev_meaningful(i).is_some_and(|p| can_precede(s.at(p)))
                && let Some(arguments) = isset_tokens(s, i)
            {
                let (merged, reached) = merge_following(s, arguments);
                changed |= merged;
                let Some(reached) = reached else {
                    break;
                };
                i = reached.max(i);
            }
        }
        changed
    }
}

fn can_precede(t: &Token) -> bool {
    t.kind == Kind::OpenTag
        || (t.kind == Kind::Punct
            && matches!(
                t.value.as_slice(),
                b"(" | b"{" | b";" | b"=" | b"&&" | b"||"
            ))
}

fn can_follow(t: &Token) -> bool {
    t.kind == Kind::CloseTag
        || (t.kind == Kind::Punct
            && matches!(t.value.as_slice(), b")" | b"}" | b";" | b"&&" | b"||"))
}

/// The tokens from "(" to ")" of the isset at i, without whitespace and comments.
fn isset_tokens(s: &Stream, i: usize) -> Option<Vec<usize>> {
    let open = s
        .next_meaningful(i)
        .filter(|&n| s.is_punct(Some(n), b"("))?;
    let close = s.match_forward(open)?;
    Some((open..=close).filter(|&j| !s.at(j).is_trivia()).collect())
}

/// Merges each "&& isset(...)" that follows the isset with the given tokens.
/// Returns where the search goes on, None at the end of the file.
fn merge_following(s: &mut Stream, first: Vec<usize>) -> (bool, Option<usize>) {
    let mut close = first[first.len() - 1];
    let mut insert_at = first[first.len() - 2] + 1;
    let mut merged = false;
    while let Some(and) = s
        .next_meaningful(close)
        .filter(|&n| s.is_punct(Some(n), b"&&"))
    {
        let Some(isset) = s.next_meaningful(and) else {
            return (merged, None);
        };
        if !s.is_keyword(Some(isset), b"isset") {
            return (merged, Some(isset));
        }
        let Some(tokens) = isset_tokens(s, isset) else {
            return (merged, Some(isset));
        };
        let Some(after) = s.next_meaningful(tokens[tokens.len() - 1]) else {
            return (merged, None);
        };
        if !can_follow(s.at(after)) {
            return (merged, Some(after));
        }
        let mut arguments = vec![
            Token::new(Kind::Punct, b","),
            Token::new(Kind::Whitespace, b" "),
        ];
        arguments.extend(tokens[1..tokens.len() - 1].iter().map(|&j| s.at(j).clone()));
        for &j in tokens.iter().chain([&isset, &and]) {
            s.clear_and_merge_space(j);
        }
        let added = arguments.len();
        s.insert_slice_at(insert_at, arguments);
        close += added;
        insert_at += added;
        merged = true;
    }
    (merged, Some(0))
}
