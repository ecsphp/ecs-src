use super::ternary_operator_spaces::is_type_colon;
use super::yield_from_array_to_yields::is_yield_from;
use crate::array_items::{set_space_after, set_space_before};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::text::is_space;
use crate::token::Kind;

/// Puts one space after keywords, comments, attributes and the colon of types,
/// and before "as" and the "use" of closures.
pub struct SingleSpaceAroundConstruct;

const KEYWORDS: &[&[u8]] = &[
    b"abstract",
    b"as",
    b"break",
    b"case",
    b"catch",
    b"class",
    b"clone",
    b"const",
    b"continue",
    b"do",
    b"echo",
    b"else",
    b"elseif",
    b"enum",
    b"extends",
    b"final",
    b"finally",
    b"for",
    b"foreach",
    b"function",
    b"global",
    b"goto",
    b"if",
    b"implements",
    b"include",
    b"include_once",
    b"instanceof",
    b"insteadof",
    b"interface",
    b"match",
    b"namespace",
    b"new",
    b"print",
    b"private",
    b"private(set)",
    b"protected",
    b"protected(set)",
    b"public",
    b"public(set)",
    b"readonly",
    b"require",
    b"require_once",
    b"return",
    b"static",
    b"switch",
    b"throw",
    b"trait",
    b"try",
    b"use",
    b"var",
    b"while",
    b"yield",
];

impl Fixer for SingleSpaceAroundConstruct {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}LanguageConstruct/SingleSpaceAroundConstructFixer.php")
    }

    fn priority(&self) -> i32 {
        36
    }

    /// "constructs_followed_by_a_single_space", "constructs_preceded_by_a_single_space"
    /// and "constructs_contain_a_single_space": the constructs to fix.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let names = |key: &str| -> Option<Vec<String>> {
            let items = options.get(key)?.as_array()?;
            let names = items.iter().filter_map(Value::as_str);
            Some(names.map(String::from).collect())
        };
        Some(Box::new(SingleSpaceAroundConstructs {
            followed: names("constructs_followed_by_a_single_space"),
            preceded: names("constructs_preceded_by_a_single_space"),
            contain: names("constructs_contain_a_single_space"),
        }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_constructs(s, &DEFAULTS)
    }
}

/// SingleSpaceAroundConstruct with the constructs of its options, None for the
/// default of an option.
struct SingleSpaceAroundConstructs {
    followed: Option<Vec<String>>,
    preceded: Option<Vec<String>>,
    contain: Option<Vec<String>>,
}

const DEFAULTS: SingleSpaceAroundConstructs = SingleSpaceAroundConstructs {
    followed: None,
    preceded: None,
    contain: None,
};

impl Fixer for SingleSpaceAroundConstructs {
    fn name(&self) -> &'static str {
        SingleSpaceAroundConstruct.name()
    }

    fn source_url(&self) -> String {
        SingleSpaceAroundConstruct.source_url()
    }

    fn priority(&self) -> i32 {
        SingleSpaceAroundConstruct.priority()
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_constructs(s, self)
    }
}

fn lists(names: &Option<Vec<String>>, default: bool, name: &str) -> bool {
    match names {
        Some(names) => names.iter().any(|n| n == name),
        None => default,
    }
}

fn fix_constructs(s: &mut Stream, options: &SingleSpaceAroundConstructs) -> bool {
    let joins_yield_from = lists(&options.contain, true, "yield_from");
    let mut changed = false;
    for i in (0..s.len()).rev() {
        if joins_yield_from && is_yield_from(s, i) {
            changed |= join_yield_from(s, i);
        }
        changed |= fix_space_after(s, i, options);
        if needs_space_before(s, i, options) {
            changed |= set_space_before(s, i, b" ");
        }
    }
    changed
}

/// "yield   from" -> "yield from"
fn join_yield_from(s: &mut Stream, i: usize) -> bool {
    let old = &s.at(i).value;
    // the line break ends a line comment between the words
    if old.contains(&b'#') || old.windows(2).any(|part| part == b"//") {
        return false;
    }
    let mut new: Vec<u8> = Vec::with_capacity(old.len());
    for &c in old {
        if !is_space(c) {
            new.push(c);
        } else if new.last() != Some(&b' ') {
            new.push(b' ');
        }
    }
    let changed = new != *old;
    if changed {
        s.set_value(i, new);
    }
    changed
}

fn needs_space_before(s: &Stream, i: usize, options: &SingleSpaceAroundConstructs) -> bool {
    let is_listed = if s.is_keyword(Some(i), b"as") {
        !s.is_member_name(i) && lists(&options.preceded, true, "as")
    } else if is_closure_use(s, i) {
        is_construct_keyword(s, i) && lists(&options.preceded, true, "use_lambda")
    } else if s.is_keyword(Some(i), b"else") {
        !s.is_member_name(i) && lists(&options.preceded, false, "else")
    } else if s.is_keyword(Some(i), b"elseif") {
        !s.is_member_name(i) && lists(&options.preceded, false, "elseif")
    } else {
        false
    };
    is_listed
        && i > 0
        && !s
            .prev_non_whitespace(i)
            .is_some_and(|p| s.at(p).is_line_comment())
}

fn is_closure_use(s: &Stream, i: usize) -> bool {
    s.is_keyword(Some(i), b"use") && s.is_punct(s.next_meaningful(i), b"(")
}

fn fix_space_after(s: &mut Stream, i: usize, options: &SingleSpaceAroundConstructs) -> bool {
    if i + 1 >= s.len() {
        return false;
    }
    let space = s.at(i + 1);
    let is_space = space.kind == Kind::Whitespace;
    let breaks_line = is_space && space.value.contains(&b'\n');
    let is_followed = match s.kind(i) {
        Kind::OpenTag if s.at(i).value != b"<?=" => {
            if !is_followed_construct(s, i, options) {
                return false;
            }
            // PHP has the first blank in the tag
            let has_more = is_space
                && space.value.len() > 1
                && !matches!(space.value[0], b'\n' | b'\r')
                && !space.value[1..].contains(&b'\n');
            if has_more {
                let first = space.value[..1].to_vec();
                s.set_value(i + 1, first);
            }
            return has_more;
        }
        Kind::OpenTag => true,
        Kind::AttributeEnd | Kind::DocComment => !breaks_line,
        // the line break ends a line comment
        // PHP-CS-Fixer splits the blanks that end a line comment before "?>" off
        // into the space after it
        Kind::Comment if s.at(i).is_line_comment() && s.at(i).value.ends_with(b" ") => false,
        Kind::Comment => {
            !breaks_line && !(s.at(i).is_line_comment() && is_space && space.has_newline())
        }
        Kind::Punct if s.is_punct(Some(i), b":") => {
            is_type_colon(s, i) || s.is_named_argument_colon(i)
        }
        Kind::Ident => is_clone(s, i),
        Kind::Keyword => {
            is_yield_from(s, i) || (is_construct_keyword(s, i) && !keeps_space(s, i, breaks_line))
        }
        _ => false,
    };
    let before_comment = breaks_line
        && s.tokens()
            .get(i + 2)
            .is_some_and(|t| matches!(t.kind, Kind::AttributeStart | Kind::DocComment));
    is_followed
        && is_followed_construct(s, i, options)
        && !before_comment
        && !s.is_any_punct(Some(i + 1), &[b",", b":", b";", b")", b"]"])
        && set_space_after(s, i, b" ")
}

/// The options list the construct at i among those a space follows.
fn is_followed_construct(s: &Stream, i: usize, options: &SingleSpaceAroundConstructs) -> bool {
    let Some(followed) = &options.followed else {
        return true;
    };
    let value = s.at(i).value.to_ascii_lowercase();
    let name = match s.kind(i) {
        Kind::OpenTag if value == b"<?=" => "open_tag_with_echo",
        Kind::OpenTag => "php_open",
        Kind::AttributeEnd => "attribute",
        Kind::DocComment => "php_doc",
        Kind::Comment => "comment",
        Kind::Punct if is_type_colon(s, i) => "type_colon",
        Kind::Punct => "named_argument",
        Kind::Ident => "clone",
        Kind::Keyword if is_yield_from(s, i) => "yield_from",
        Kind::Keyword => match value.as_slice() {
            b"private(set)" => "private_set",
            b"protected(set)" => "protected_set",
            b"public(set)" => "public_set",
            b"use" if is_closure_use(s, i) => "use_lambda",
            b"use" if s.in_class_like_body(i) => "use_trait",
            b"const" if is_import(s, i) => "const_import",
            b"function" if is_import(s, i) => "function_import",
            keyword => return followed.iter().any(|n| n.as_bytes() == keyword),
        },
        _ => return false,
    };
    followed.iter().any(|n| n == name)
}

/// "clone", not "\clone" or the name of a method or constant
fn is_clone(s: &Stream, i: usize) -> bool {
    let prev = s.prev_meaningful(i);
    s.at(i).value.eq_ignore_ascii_case(b"clone")
        && !s.is_member_name(i)
        && !s.is_any_keyword(prev, &[b"function", b"const"])
        && !s.is_punct(prev, b"\\")
        && !prev.is_some_and(|p| returns_reference(s, p))
}

/// The "&" of "function &foo()"
fn returns_reference(s: &Stream, i: usize) -> bool {
    s.is_punct(Some(i), b"&") && s.is_any_keyword(s.prev_meaningful(i), &[b"function", b"fn"])
}

fn is_construct_keyword(s: &Stream, i: usize) -> bool {
    if !s.is_any_keyword(Some(i), KEYWORDS) {
        return false;
    }
    let next = s.next_meaningful(i);
    let names_argument = next.is_some_and(|colon| s.is_named_argument_colon(colon));
    let is_called = s.is_keyword(Some(i), b"readonly") && s.is_punct(next, b"(");
    let is_name = s.is_keyword(Some(i), b"enum")
        && !s
            .next_non_whitespace(i)
            .is_some_and(|name| s.kind(name) == Kind::Ident);
    !names_argument
        && !is_called
        && !is_name
        && !s.is_member_name(i)
        && !s
            .prev_meaningful(i)
            .is_some_and(|p| returns_reference(s, p))
}

/// The space after the keyword at i stays as it is.
fn keeps_space(s: &Stream, i: usize, breaks_line: bool) -> bool {
    let next = s.next_meaningful(i);
    match s.at(i).value.to_ascii_lowercase().as_slice() {
        b"static" => !next.is_some_and(|n| {
            matches!(s.kind(n), Kind::Ident | Kind::Variable)
                || s.is_any_keyword(next, &[b"fn", b"function", b"array"])
                || s.is_any_punct(next, &[b"\\", b"?"])
        }),
        b"class" => s.is_punct(next, b"("),
        b"clone" => s.is_punct(Some(i + 1), b"("),
        b"extends" | b"implements" => lists_types_on_lines(s, i),
        b"return" => breaks_line && returns_on_lines(s, i + 2),
        b"const" => lists_constants_on_lines(s, i) && !is_import(s, i),
        _ => false,
    }
}

/// The value after "return" has a line break.
fn returns_on_lines(s: &Stream, start: usize) -> bool {
    let mut nested = 0;
    for i in start..s.len() - 1 {
        let t = s.at(i);
        if t.value.contains(&b'\n') {
            return true;
        }
        if s.is_punct(Some(i), b"{") {
            nested += 1;
        } else if s.is_punct(Some(i), b"}") {
            nested -= 1;
        } else if nested == 0 && (s.is_punct(Some(i), b";") || t.kind == Kind::CloseTag) {
            return false;
        }
    }
    false
}

fn lists_types_on_lines(s: &Stream, i: usize) -> bool {
    let mut has_many = false;
    for j in i + 1..s.len() {
        if s.is_punct(Some(j), b"{") {
            return false;
        }
        if s.is_punct(Some(j), b",") {
            has_many = true;
        } else if has_many && s.at(j).value.contains(&b'\n') {
            return true;
        }
    }
    false
}

fn lists_constants_on_lines(s: &Stream, i: usize) -> bool {
    let (mut has_many, mut has_break) = (false, false);
    let mut j = i + 1;
    while j < s.len() {
        has_break |= s.at(j).value.contains(&b'\n');
        has_many |= s.is_punct(Some(j), b",");
        if s.is_punct(Some(j), b";") || s.kind(j) == Kind::CloseTag {
            break;
        }
        let end = match s.kind(j) {
            Kind::AttributeStart => s.attribute_end(j),
            _ if s.is_cast_paren(j) => None,
            _ => s.match_forward(j),
        };
        j = end.unwrap_or(j) + 1;
    }
    has_many && has_break
}

/// "use const A" or "use A\{const B}"
fn is_import(s: &Stream, i: usize) -> bool {
    if s.is_keyword(s.prev_meaningful(i), b"use") {
        return true;
    }
    let end = s
        .next_punct(i, &[b"=", b"(", b"}"])
        .filter(|&end| s.is_punct(Some(end), b"}"));
    let before = end
        .and_then(|end| s.match_backward(end))
        .and_then(|open| s.prev_meaningful(open));
    s.is_punct(before, b"\\")
}
