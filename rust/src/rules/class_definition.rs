use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Normalizes the whitespace of a class declaration and puts readonly last.
#[derive(Clone, Copy)]
pub struct ClassDefinition {
    pub single_line: bool,
    pub single_item_single_line: bool,
    pub multi_line_extends_each_single_line: bool,
    pub space_before_parenthesis: bool,
    pub inline_constructor_arguments: bool,
}

impl Default for ClassDefinition {
    fn default() -> Self {
        ClassDefinition {
            single_line: false,
            single_item_single_line: false,
            multi_line_extends_each_single_line: false,
            space_before_parenthesis: false,
            inline_constructor_arguments: true,
        }
    }
}

impl Fixer for ClassDefinition {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\ClassNotation\ClassDefinitionFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}ClassNotation/ClassDefinitionFixer.php")
    }

    fn priority(&self) -> i32 {
        36
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = *self;
        let flag = |name: &str, field: &mut bool| {
            if let Some(v) = options.get(name).and_then(Value::as_bool) {
                *field = v;
            }
        };
        flag("single_line", &mut f.single_line);
        flag("single_item_single_line", &mut f.single_item_single_line);
        flag(
            "multi_line_extends_each_single_line",
            &mut f.multi_line_extends_each_single_line,
        );
        flag("space_before_parenthesis", &mut f.space_before_parenthesis);
        flag(
            "inline_constructor_arguments",
            &mut f.inline_constructor_arguments,
        );
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        // from the end, so the indexes before stay valid
        for i in (1..s.len().saturating_sub(3)).rev() {
            if s.is_class_like(i)
                && (!s.is_keyword(Some(i), b"enum")
                    || s.next_non_whitespace(i)
                        .is_some_and(|n| s.kind(n) == Kind::Ident))
                && !s.is_member_name(i)
                && !s
                    .next_meaningful(i)
                    .is_some_and(|n| s.is_named_argument_colon(n))
            {
                changed |= self.fix_definition(s, i);
            }
        }
        s.clear_empty_tokens();
        changed
    }
}

/// An extends or implements with the names after it.
struct Inheritance {
    start: usize,
    count: usize,
    is_multi_line: bool,
}

impl ClassDefinition {
    /// Returns whether it changed anything. Removed whitespace is only cleared.
    fn fix_definition(&self, s: &mut Stream, class: usize) -> bool {
        let Some(open) = open_brace(s, class) else {
            return false;
        };
        let is_anonymous = s.is_anonymous_class(class);
        let start = if is_anonymous {
            (0..class)
                .rev()
                .find(|&j| s.is_keyword(Some(j), b"new"))
                .unwrap_or(class)
        } else {
            first_modifier(s, class)
        };
        let before: Vec<Token> = s.tokens()[start..=open].to_vec();

        let can_implement = s.is_any_keyword(Some(class), &[b"class", b"enum"]);
        let mut implements =
            find_inheritance(s, class, open, b"implements").filter(|_| can_implement);
        let mut extends = find_inheritance(s, class, open, b"extends")
            .filter(|_| !s.is_keyword(Some(class), b"trait"));
        if let Some(implements) = &mut implements {
            let end = s.prev_non_whitespace(open).unwrap_or(open);
            self.fix_inheritance(s, implements, end, true);
        }
        if let Some(extends) = &mut extends {
            let after = implements
                .as_ref()
                .map_or(open, |implements| implements.start);
            let end = s.prev_non_whitespace(after).unwrap_or(after);
            self.fix_inheritance(s, extends, end, false);
        }
        let last = implements.as_ref().or(extends.as_ref());
        let on_next_line = !is_anonymous || last.is_some_and(|last| last.is_multi_line);
        fix_space_before_brace(s, class, on_next_line);
        let header_end = match implements.or(extends) {
            Some(inheritance) => Some(inheritance.start),
            None => open_brace(s, class).and_then(|open| s.prev_non_whitespace(open)),
        };
        let mut header_end = header_end.unwrap_or(class);
        if is_anonymous && !self.inline_constructor_arguments {
            // extends and implements, then the constructor arguments stay as they are
            while !s.is_punct(Some(header_end), b")") && !s.is_keyword(Some(header_end), b"class") {
                let Some(prev) = s.prev_meaningful(header_end) else {
                    break;
                };
                self.make_single_line(s, prev, header_end);
                header_end = prev;
            }
            if s.is_punct(Some(header_end), b")") {
                header_end = s.match_backward(header_end).unwrap_or(header_end);
            }
        }
        self.make_single_line(s, start, header_end);
        if !is_anonymous {
            sort_modifiers(s, start, class);
        }

        let end = open_brace(s, class).unwrap_or(class);
        let values = |tokens: &[Token]| -> Vec<u8> {
            tokens
                .iter()
                .flat_map(|t| t.value.iter().copied())
                .collect()
        };
        values(&before) != values(&s.tokens()[start..=end])
    }

    /// ClassDefinitionFixer::fixClassyDefinitionImplements and Extends
    fn fix_inheritance(
        &self,
        s: &mut Stream,
        inheritance: &mut Inheritance,
        end: usize,
        implements: bool,
    ) {
        if self.single_line
            || !inheritance.is_multi_line
            || (self.single_item_single_line && inheritance.count == 1)
        {
            self.make_single_line(s, inheritance.start, end);
            inheritance.is_multi_line = false;
        } else if implements || self.multi_line_extends_each_single_line {
            self.one_per_line(s, inheritance.start, end);
            inheritance.is_multi_line = true;
        }
    }
}

fn open_brace(s: &Stream, class: usize) -> Option<usize> {
    (class + 1..s.len()).find(|&j| s.is_punct(Some(j), b"{"))
}

fn first_modifier(s: &Stream, class: usize) -> usize {
    let mut start = class;
    while let Some(p) = s
        .prev_meaningful(start)
        .filter(|&p| s.is_any_keyword(Some(p), &[b"final", b"abstract", b"readonly"]))
    {
        start = p;
    }
    start
}

fn find_inheritance(s: &Stream, class: usize, open: usize, word: &[u8]) -> Option<Inheritance> {
    let start = (class..=open).find(|&j| s.is_keyword(Some(j), word))?;
    let mut end = (start + 1..=open)
        .find(|&j| j == open || s.is_any_keyword(Some(j), &[b"extends", b"implements"]))?;
    if end == open {
        end = s.prev_non_whitespace(open)?;
    }
    let is_multi_line = (start + 1..end).any(|j| s.at(j).value.contains(&b'\n'));
    let count = 1
        + (start + 1..end)
            .filter(|&j| s.is_punct(Some(j), b","))
            .count();
    Some(Inheritance {
        start,
        count,
        is_multi_line,
    })
}

/// Puts the "{" on the next line, or one space before it.
fn fix_space_before_brace(s: &mut Stream, class: usize, on_next_line: bool) {
    let Some(open) = open_brace(s, class) else {
        return;
    };
    let space = Token::new(Kind::Whitespace, if on_next_line { b"\n" } else { b" " });
    if on_next_line && s.at(open - 1).value.contains(&b'\n') {
        return;
    }
    if s.kind(open - 1) != Kind::Whitespace {
        s.insert_at(open, space);
        return;
    }
    let follows_comment = s
        .prev_non_whitespace(open - 1)
        .is_some_and(|p| s.at(p).is_comment());
    if on_next_line || !follows_comment {
        s.set(open - 1, space);
    }
}

impl ClassDefinition {
    /// ClassDefinitionFixer::makeClassyDefinitionSingleLine
    fn make_single_line(&self, s: &mut Stream, start: usize, end: usize) {
        let space = || Token::new(Kind::Whitespace, b" ");
        for i in (start..=end).rev() {
            if s.kind(i) == Kind::Whitespace {
                match Self::single_line_space(s, i, self.space_before_parenthesis) {
                    Some(true) => s.set(i, space()),
                    Some(false) => s.clear(i),
                    None => {}
                }
            } else if s.is_punct(Some(i), b",") {
                if s.kind(i + 1) != Kind::Whitespace {
                    s.insert_at(i + 1, space());
                }
            } else if self.space_before_parenthesis
                && s.is_keyword(Some(i), b"class")
                && s.kind(i + 1) != Kind::Whitespace
            {
                s.insert_at(i + 1, space());
            } else if s.at(i).is_comment() {
                let lacks_space = |t: &Token| t.kind != Kind::Whitespace && !t.is_comment();
                if lacks_space(s.at(i + 1)) && !s.at(i).value.contains(&b'\n') {
                    s.insert_at(i + 1, space());
                }
                if lacks_space(s.at(i - 1)) {
                    s.insert_at(i, space());
                }
            }
        }
    }

    /// Whether the whitespace at i becomes a space or goes; None when it stays.
    fn single_line_space(s: &Stream, i: usize, space_before_parenthesis: bool) -> Option<bool> {
        let (prev, next) = (s.at(i - 1), s.at(i + 1));
        if s.at(i).value.contains(&b'\n')
            && (prev.kind == Kind::AttributeEnd
                || next.kind == Kind::AttributeStart
                || prev.kind == Kind::DocComment
                || next.kind == Kind::DocComment
                || (prev.is_comment() && prev.value.ends_with(b"]"))
                || (next.is_comment() && next.value.starts_with(b"#[")))
        {
            return None;
        }
        if prev.is_comment() {
            let is_line_comment = prev.value.starts_with(b"//") || prev.value.starts_with(b"#");
            return (!is_line_comment).then_some(true);
        }
        if next.is_comment() {
            return (!next.value.starts_with(b"//")).then_some(true);
        }
        if s.is_keyword(Some(i - 1), b"class") && next.is(Kind::Punct, b"(") {
            return Some(space_before_parenthesis);
        }
        let goes = (!prev.is(Kind::Punct, b",") && s.is_any_punct(Some(i + 1), &[b",", b")"]))
            || prev.is(Kind::Punct, b"(");
        Some(!goes)
    }

    /// ClassDefinitionFixer::makeClassyInheritancePartMultiLine
    fn one_per_line(&self, s: &mut Stream, start: usize, end: usize) {
        let mut i = end;
        while i > start {
            let Some(prev) = (0..i).rev().find(|&j| {
                s.is_punct(Some(j), b",") || s.is_any_keyword(Some(j), &[b"implements", b"extends"])
            }) else {
                return;
            };
            let Some(name) = s.next_meaningful(prev) else {
                return;
            };
            self.make_single_line(s, name, i);
            let is_on_own_line = (prev + 1..=name).any(|j| s.at(j).value.contains(&b'\n'));
            if !is_on_own_line {
                let line_break =
                    Token::new(Kind::Whitespace, [b"\n", s.indent().as_bytes()].concat());
                if s.kind(name - 1) == Kind::Whitespace {
                    s.set(name - 1, line_break);
                } else {
                    s.insert_at(name, line_break);
                }
            }
            i = prev;
        }
    }
}

/// "readonly final class" -> "final readonly class"
fn sort_modifiers(s: &mut Stream, start: usize, class: usize) {
    let find = |words: &[&[u8]]| (start..class).find(|&j| s.is_any_keyword(Some(j), words));
    if let (Some(readonly), Some(other)) = (find(&[b"readonly"]), find(&[b"final", b"abstract"]))
        && readonly < other
    {
        let (first, second) = (s.at(other).clone(), s.at(readonly).clone());
        s.set(readonly, first);
        s.set(other, second);
    }
}
