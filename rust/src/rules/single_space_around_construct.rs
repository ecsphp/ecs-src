use super::ternary_operator_spaces::is_type_colon;
use super::yield_from_array_to_yields::is_yield_from;
use crate::array_items::{set_space_after, set_space_before};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::stream::Stream;
use crate::text::is_space;
use crate::token::Kind;

/// Puts one space after keywords, comments, attributes and the colon of types,
/// and before "as" and the "use" of closures. Each option lists the names of
/// its constructs, None for the default ones.
#[derive(Clone, Default)]
pub struct SingleSpaceAroundConstruct {
    pub constructs_contain_a_single_space: Option<Vec<String>>,
    pub constructs_followed_by_a_single_space: Option<Vec<String>>,
    pub constructs_preceded_by_a_single_space: Option<Vec<String>>,
}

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

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut f = self.clone();
        for (key, constructs) in [
            (
                "constructs_contain_a_single_space",
                &mut f.constructs_contain_a_single_space,
            ),
            (
                "constructs_followed_by_a_single_space",
                &mut f.constructs_followed_by_a_single_space,
            ),
            (
                "constructs_preceded_by_a_single_space",
                &mut f.constructs_preceded_by_a_single_space,
            ),
        ] {
            if let Some(list) = options.get(key).and_then(Value::as_array) {
                let names = list.iter().filter_map(Value::as_str);
                *constructs = Some(names.map(str::to_string).collect());
            }
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let contain = &self.constructs_contain_a_single_space;
        let followed = &self.constructs_followed_by_a_single_space;
        let preceded = &self.constructs_preceded_by_a_single_space;
        if contain.is_none() && followed.is_none() && preceded.is_none() {
            return fix_constructs(s, false);
        }
        let has = |names: &Vec<String>, name: &[u8]| names.iter().any(|n| n.as_bytes() == name);
        let mut changed = false;
        if contain
            .as_ref()
            .is_none_or(|names| has(names, b"yield_from"))
        {
            for i in 0..s.len() {
                changed |= is_yield_from(s, i) && join_yield_from(s, i);
            }
        }
        for i in (1..s.len()).rev() {
            let name = preceded_construct(s, i);
            let is_preceded = match preceded {
                Some(names) => has(names, name),
                None => matches!(name, b"as" | b"use_lambda"),
            };
            let after_line_comment = s
                .prev_non_whitespace(i)
                .is_some_and(|p| s.at(p).is_line_comment());
            if !name.is_empty() && is_preceded && !after_line_comment {
                changed |= set_space_before(s, i, b" ");
            }
        }
        for i in (0..s.len().saturating_sub(1)).rev() {
            let is_followed = construct(s, i)
                .is_some_and(|name| followed.as_ref().is_none_or(|names| has(names, &name)));
            changed |= is_followed && fix_space_after(s, i, false);
        }
        changed
    }
}

/// The name of the construct at i that can get a space before it, or nothing.
fn preceded_construct(s: &Stream, i: usize) -> &'static [u8] {
    if s.is_member_name(i) {
        return b"";
    }
    if is_construct_keyword(s, i) && is_closure_use(s, i) {
        return b"use_lambda";
    }
    let names: [&[u8]; 3] = [b"as", b"else", b"elseif"];
    let name = names.into_iter().find(|name| s.is_keyword(Some(i), name));
    name.unwrap_or_default()
}

/// The name of the construct at i, as the options list it.
fn construct(s: &Stream, i: usize) -> Option<Vec<u8>> {
    let t = s.at(i);
    let name: &[u8] = match t.kind {
        Kind::AttributeEnd => b"attribute",
        Kind::Comment => b"comment",
        Kind::DocComment => b"php_doc",
        Kind::OpenTag if t.value == b"<?=" => b"open_tag_with_echo",
        Kind::OpenTag => b"php_open",
        Kind::Punct if s.is_punct(Some(i), b":") && is_type_colon(s, i) => b"type_colon",
        Kind::Punct if s.is_punct(Some(i), b":") && s.is_named_argument_colon(i) => {
            b"named_argument"
        }
        Kind::Ident if is_clone(s, i) => b"clone",
        Kind::Keyword if is_yield_from(s, i) => b"yield_from",
        Kind::Keyword if is_construct_keyword(s, i) => {
            let lower = t.value.to_ascii_lowercase();
            if let Some(visibility) = lower.strip_suffix(b"(set)") {
                return Some([visibility, b"_set"].concat());
            }
            return Some(match lower.as_slice() {
                b"use" if is_closure_use(s, i) => b"use_lambda".to_vec(),
                b"use" if s.in_class_like_body(i) => b"use_trait".to_vec(),
                b"const" | b"function" if is_import(s, i) => [&lower, &b"_import"[..]].concat(),
                _ => lower,
            });
        }
        _ => return None,
    };
    Some(name.to_vec())
}

/// SingleSpaceAroundConstruct as the deprecated SingleSpaceAfterConstructFixer
/// configures it: nothing before a construct, and nothing after the colon of a
/// type or after "public(set)" and the like.
pub struct SingleSpaceAfterConstruct;

impl Fixer for SingleSpaceAfterConstruct {
    fn name(&self) -> &'static str {
        SingleSpaceAroundConstruct::default().name()
    }

    fn source_url(&self) -> String {
        SingleSpaceAroundConstruct::default().source_url()
    }

    fn priority(&self) -> i32 {
        SingleSpaceAroundConstruct::default().priority()
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_constructs(s, true)
    }
}

fn fix_constructs(s: &mut Stream, after_only: bool) -> bool {
    let mut changed = false;
    for i in (0..s.len()).rev() {
        if is_yield_from(s, i) {
            changed |= join_yield_from(s, i);
        }
        changed |= fix_space_after(s, i, after_only);
        if !after_only && needs_space_before(s, i) {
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

fn needs_space_before(s: &Stream, i: usize) -> bool {
    let is_construct = (s.is_keyword(Some(i), b"as") && !s.is_member_name(i))
        || (is_construct_keyword(s, i) && is_closure_use(s, i));
    is_construct
        && i > 0
        && !s
            .prev_non_whitespace(i)
            .is_some_and(|p| s.at(p).is_line_comment())
}

fn is_closure_use(s: &Stream, i: usize) -> bool {
    s.is_keyword(Some(i), b"use") && s.is_punct(s.next_meaningful(i), b"(")
}

fn fix_space_after(s: &mut Stream, i: usize, after_only: bool) -> bool {
    if i + 1 >= s.len() {
        return false;
    }
    let space = s.at(i + 1);
    let is_space = space.kind == Kind::Whitespace;
    let breaks_line = is_space && space.value.contains(&b'\n');
    let is_followed = match s.kind(i) {
        Kind::OpenTag if s.at(i).value != b"<?=" => {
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
        Kind::Comment => {
            !breaks_line && !(s.at(i).is_line_comment() && is_space && space.has_newline())
        }
        Kind::Punct if s.is_punct(Some(i), b":") => {
            if is_type_colon(s, i) {
                !after_only
            } else {
                s.is_named_argument_colon(i)
            }
        }
        Kind::Ident => is_clone(s, i),
        Kind::Keyword if after_only && s.at(i).value.to_ascii_lowercase().ends_with(b"(set)") => {
            false
        }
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
        && !before_comment
        && !s.is_any_punct(Some(i + 1), &[b",", b":", b";", b")", b"]"])
        && set_space_after(s, i, b" ")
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
