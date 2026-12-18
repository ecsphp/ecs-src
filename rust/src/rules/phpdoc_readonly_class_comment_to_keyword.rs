use crate::calls::space;
use crate::class_like::{MemberKind, body_members, body_open};
use crate::docblock::{DocLine, Docblock};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Turns the "@readonly" of a class into the keyword.
pub struct PhpdocReadonlyClassCommentToKeyword;

impl Fixer for PhpdocReadonlyClassCommentToKeyword {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\PhpdocReadonlyClassCommentToKeywordFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/PhpdocReadonlyClassCommentToKeywordFixer.php")
    }

    fn priority(&self) -> i32 {
        4
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut i = 0;
        while i < s.len() {
            if let Some(doc) = readonly_doc(s, i) {
                changed |= move_to_class(s, i, doc);
            }
            i += 1;
        }
        s.clear_empty_tokens();
        changed
    }
}

fn readonly_doc(s: &Stream, i: usize) -> Option<Docblock> {
    if s.kind(i) != Kind::DocComment {
        return None;
    }
    Docblock::parse(&s.at(i).value).filter(|doc| doc.lines.iter().any(is_readonly))
}

fn is_readonly(line: &DocLine) -> bool {
    let start = line.content.iter().take_while(|&&c| c == b' ').count();
    line.content[start..].strip_prefix(b"@").is_some_and(|tag| {
        let is_name = |c: &&u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-');
        let len = tag.iter().take_while(is_name).count();
        tag[..len].eq_ignore_ascii_case(b"readonly")
    })
}

fn move_to_class(s: &mut Stream, i: usize, mut doc: Docblock) -> bool {
    const MODIFIERS: &[&[u8]] = &[
        b"abstract",
        b"final",
        b"private",
        b"public",
        b"protected",
        b"readonly",
    ];
    let mut class = s.next_meaningful(i);
    let mut has_keyword = false;
    while let Some(modifier) = class.filter(|_| s.is_any_keyword(class, MODIFIERS)) {
        has_keyword |= s.is_keyword(class, b"readonly");
        class = s.next_meaningful(modifier);
    }
    let Some(class) = class.filter(|_| s.is_keyword(class, b"class")) else {
        return false;
    };
    if !has_keyword && !can_be_readonly(s, class) {
        return false;
    }
    if !has_keyword {
        s.insert_slice_at(class, vec![Token::new(Kind::Keyword, b"readonly"), space()]);
    }
    if doc.is_single_line() {
        s.clear_and_merge_space(i);
    } else {
        doc.lines.retain(|line| !is_readonly(line));
        s.set_value(i, doc.render());
    }
    true
}

/// Readonly properties need a type and can not be static.
fn can_be_readonly(s: &Stream, class: usize) -> bool {
    const MODIFIERS: &[&[u8]] = &[
        b"public",
        b"protected",
        b"private",
        b"var",
        b"static",
        b"readonly",
    ];
    let members = body_open(s, class).map_or(Vec::new(), |open| body_members(s, open));
    members
        .iter()
        .filter(|member| {
            matches!(
                member.kind,
                MemberKind::Property | MemberKind::PromotedProperty
            )
        })
        .all(|property| {
            let mut before = s.prev_meaningful(property.index);
            if s.is_any_keyword(before, MODIFIERS) {
                return false;
            }
            while let Some(i) =
                before.filter(|_| !s.is_any_punct(before, &[b";", b"{", b"}", b"("]))
            {
                if s.is_keyword(before, b"static") {
                    return false;
                }
                before = s.prev_meaningful(i);
            }
            true
        })
}
