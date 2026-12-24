use crate::doctrine::{
    Token, Type, annotation_end, edit_annotations_ignoring, ignored_tags_option,
};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;

/// Fixes the space around parentheses, commas and assignments in Doctrine
/// annotations. A spacing is Some(true) to add the space, Some(false) to remove
/// it and None to keep it.
#[derive(Clone)]
pub struct DoctrineAnnotationSpaces {
    pub ignored_tags: Option<Vec<Vec<u8>>>,
    pub around_parentheses: bool,
    pub around_commas: bool,
    pub before_argument_assignments: Option<bool>,
    pub after_argument_assignments: Option<bool>,
    pub before_array_assignments_equals: Option<bool>,
    pub after_array_assignments_equals: Option<bool>,
    pub before_array_assignments_colon: Option<bool>,
    pub after_array_assignments_colon: Option<bool>,
}

impl Default for DoctrineAnnotationSpaces {
    fn default() -> Self {
        DoctrineAnnotationSpaces {
            ignored_tags: None,
            around_parentheses: true,
            around_commas: true,
            before_argument_assignments: Some(false),
            after_argument_assignments: Some(false),
            before_array_assignments_equals: Some(true),
            after_array_assignments_equals: Some(true),
            before_array_assignments_colon: Some(true),
            after_array_assignments_colon: Some(true),
        }
    }
}

impl Fixer for DoctrineAnnotationSpaces {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationSpacesFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}DoctrineAnnotation/DoctrineAnnotationSpacesFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        if let Some(tags) = ignored_tags_option(options) {
            f.ignored_tags = Some(tags);
        }
        if let Some(v) = options.get("around_parentheses").and_then(Value::as_bool) {
            f.around_parentheses = v;
        }
        if let Some(v) = options.get("around_commas").and_then(Value::as_bool) {
            f.around_commas = v;
        }
        for (key, spacing) in [
            (
                "before_argument_assignments",
                &mut f.before_argument_assignments,
            ),
            (
                "after_argument_assignments",
                &mut f.after_argument_assignments,
            ),
            (
                "before_array_assignments_equals",
                &mut f.before_array_assignments_equals,
            ),
            (
                "after_array_assignments_equals",
                &mut f.after_array_assignments_equals,
            ),
            (
                "before_array_assignments_colon",
                &mut f.before_array_assignments_colon,
            ),
            (
                "after_array_assignments_colon",
                &mut f.after_array_assignments_colon,
            ),
        ] {
            match options.get(key) {
                Some(Value::Null) => *spacing = None,
                Some(Value::Bool(add)) => *spacing = Some(*add),
                _ => {}
            }
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        edit_annotations_ignoring(s, self.ignored_tags.as_deref(), |tokens| {
            if self.around_parentheses {
                trim_parentheses(tokens);
            }
            if self.around_commas {
                space_commas(tokens);
            }
            self.space_assignments(tokens);
        })
    }
}

impl DoctrineAnnotationSpaces {
    /// "@Foo(a=1, {b = 2})"
    fn space_assignments(&self, tokens: &mut Vec<Token>) {
        let mut scopes = Vec::new();
        let mut i = 0;
        while i < tokens.len() {
            let kind = tokens[i].kind;
            let (before, after) = match (scopes.last(), kind) {
                (Some(&Type::CloseParen), Type::Equals) => (
                    self.before_argument_assignments,
                    self.after_argument_assignments,
                ),
                (Some(&Type::CloseCurly), Type::Equals) => (
                    self.before_array_assignments_equals,
                    self.after_array_assignments_equals,
                ),
                (Some(&Type::CloseCurly), Type::Colon) => (
                    self.before_array_assignments_colon,
                    self.after_array_assignments_colon,
                ),
                _ => (None, None),
            };
            if scopes.last() == Some(&kind) {
                scopes.pop();
            } else if kind == Type::At {
                scopes.push(Type::CloseParen);
            } else if kind == Type::OpenCurly {
                scopes.push(Type::CloseCurly);
            } else if before.is_some() || after.is_some() {
                if i + 1 < tokens.len() {
                    update_space(tokens, i + 1, i + 1, after);
                }
                i += usize::from(update_space(tokens, i - 1, i, before));
            }
            i += 1;
        }
    }
}

/// Returns whether it added a token.
fn update_space(tokens: &mut Vec<Token>, i: usize, new: usize, spacing: Option<bool>) -> bool {
    match spacing {
        Some(true) => set_space(tokens, i, new),
        Some(false) => {
            clear_space(&mut tokens[i]);
            false
        }
        None => false,
    }
}

fn clear_space(t: &mut Token) {
    if t.is_space() {
        t.content.clear();
    }
}

fn trim_parentheses(tokens: &mut [Token]) {
    let mut end = None;
    for i in 0..tokens.len() {
        if end.is_some_and(|end| i > end) {
            end = None;
            continue;
        }
        if end.is_none() {
            if tokens[i].kind == Type::At {
                end = annotation_end(tokens, i);
            }
            continue;
        }
        let inner = match tokens[i].kind {
            Type::OpenParen => {
                clear_space(&mut tokens[i - 1]);
                i + 1
            }
            Type::CloseParen => i - 1,
            _ => continue,
        };
        if let Some(t) = tokens.get_mut(inner).filter(|t| !t.has_newline()) {
            clear_space(t);
        }
    }
}

/// Like PHP-CS-Fixer, misses commas at the end when it adds blanks before them.
fn space_commas(tokens: &mut Vec<Token>) {
    let mut end = None;
    let mut i = 0;
    while i < tokens.len() {
        if end.is_none() {
            if tokens[i].kind == Type::At {
                end = annotation_end(tokens, i);
            }
        } else if end == Some(i) {
            end = None;
        } else if tokens[i].kind == Type::Comma {
            clear_space(&mut tokens[i - 1]);
            let is_spaced = |t: &Token| {
                t.content
                    .first()
                    .is_some_and(|c| c.is_ascii_whitespace() || *c == 0x0b)
            };
            if tokens.get(i + 1).is_some_and(|t| !is_spaced(t)) {
                tokens.insert(i + 1, Token::space(b" "));
            }
        }
        i += 1;
    }
}

/// Makes the token at i one blank, or adds one at the index new. Returns
/// whether it added one.
fn set_space(tokens: &mut Vec<Token>, i: usize, new: usize) -> bool {
    if tokens[i].is_space() {
        tokens[i].content = b" ".to_vec();
        return false;
    }
    tokens.insert(new, Token::space(b" "));
    true
}
