use crate::calls::{punct, relex, space};
use crate::class_like::{MemberKind, body_members, body_open};
use crate::fixer::{Fixer, SLEVOMAT_SOURCE_BASE};
use crate::json::Value;
use crate::phpcs::line_end;
use crate::sniff_properties;
use crate::statements::{
    breaks_between, condition, line_breaks, semicolon, spaces_to_tabs, with_joined_space,
};
use crate::stream::Stream;
use crate::token::{Kind, Token};
use crate::type_expression::parse_types;
use crate::with_options::with_options;

/// Moves a property that the constructor only fills from a parameter there:
/// "__construct(private int $a)".
pub struct RequireConstructorPropertyPromotion;

impl Fixer for RequireConstructorPropertyPromotion {
    fn name(&self) -> &'static str {
        r"SlevomatCodingStandard\Sniffs\Classes\RequireConstructorPropertyPromotionSniff"
    }

    fn source_url(&self) -> String {
        format!("{SLEVOMAT_SOURCE_BASE}Sniffs/Classes/RequireConstructorPropertyPromotionSniff.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    /// Only a file with a constructor to promote into.
    fn is_candidate(&self, s: &Stream) -> bool {
        s.index().has_word(b"__construct")
    }

    /// "enable": false turns the sniff off, as on a PHP without promotion.
    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let enable = sniff_properties::bool(options, "enable", true);
        with_options(RequireConstructorPropertyPromotion, enable, |&enable, s| {
            enable && RequireConstructorPropertyPromotion.fix(s)
        })
    }

    fn fix(&self, s: &mut Stream) -> bool {
        with_joined_space(s, |s| {
            let mut changed = false;
            while let Some(promotion) = (0..s.len())
                .filter(|&i| s.is_class_like(i))
                .find_map(|i| find_promotion(s, i))
            {
                promotion.apply(s);
                relex(s);
                changed = true;
            }
            changed
        })
    }
}

struct Promotion {
    /// The property with its doc comment.
    property: (usize, usize),
    modifiers: Vec<Token>,
    default: Vec<Token>,
    /// First token and variable of the parameter.
    parameter: (usize, usize),
    assignment: (usize, usize),
}

impl Promotion {
    fn apply(self, s: &mut Stream) {
        let (first, variable) = self.parameter;
        let edits = [
            (variable + 1, self.default),
            (first, [self.modifiers, vec![space()]].concat()),
        ];
        // the property can stand before or after the constructor
        let is_first = self.property.0 < first;
        if !is_first {
            remove_lines(s, self.property, true);
        }
        remove_lines(s, self.assignment, false);
        for (at, tokens) in edits {
            s.insert_slice_at(at, tokens);
        }
        if is_first {
            remove_lines(s, self.property, true);
        }
    }
}

fn find_promotion(s: &Stream, class: usize) -> Option<Promotion> {
    let members = body_members(s, body_open(s, class)?);
    let constructor = members.iter().find_map(|member| {
        let name = s.next_meaningful(member.index)?;
        (member.kind == MemberKind::Method && s.at(name).value.eq_ignore_ascii_case(b"__construct"))
            .then_some(name)
    })?;
    let (open, close) = condition(s, constructor)?;
    let body = s
        .next_meaningful(close)
        .filter(|&n| s.is_punct(Some(n), b"{"))?;
    let body = (body, s.match_forward(body)?);
    let properties: Vec<usize> = members
        .iter()
        .filter(|member| member.kind == MemberKind::Property)
        .map(|member| member.index)
        .collect();
    (open + 1..close)
        .filter(|&i| s.kind(i) == Kind::Variable)
        .find_map(|parameter| {
            let name = &s.at(parameter).value;
            let property = *properties.iter().find(|&&p| s.at(p).value == *name)?;
            promotion(s, open, parameter, property, body)
        })
}

fn promotion(
    s: &Stream,
    open: usize,
    parameter: usize,
    property: usize,
    body: (usize, usize),
) -> Option<Promotion> {
    let starts_parameter =
        |i: usize| i == open || s.is_punct(Some(i), b",") || s.kind(i) == Kind::AttributeEnd;
    let before = (open..parameter).rev().find(|&i| starts_parameter(i))?;
    let first = s.next_meaningful(before)?;
    let is_by_reference = s.is_any_punct(s.prev_meaningful(parameter), &[b"&", b"..."]);
    if is_by_reference || is_modifier(s, first) || s.is_keyword(Some(first), b"callable") {
        return None;
    }
    let start = (0..property)
        .rev()
        .find(|&i| s.is_any_punct(Some(i), &[b";", b"{", b"}"]))
        .and_then(|i| s.next_meaningful(i))?;
    let end = semicolon(s, property)?;
    if (start..property).any(|i| s.kind(i) == Kind::AttributeEnd) {
        return None;
    }
    let type_start = (start..=property).find(|&i| !s.at(i).is_trivia() && !is_modifier(s, i))?;
    let last_modifier = s.prev_meaningful(type_start).filter(|&p| p >= start)?;
    // only these fit a parameter
    let fits = |i: usize| !s.is_any_keyword(Some(i), &[b"static", b"var", b"final", b"abstract"]);
    if !(start..=last_modifier).all(fits)
        || code(s, type_start, property) != code(s, first, parameter)
    {
        return None;
    }
    let after = s.next_meaningful(property)?;
    let default = match s.at(after).value.as_slice() {
        b"=" => default_value(s, after, end),
        b";" => Vec::new(),
        _ => return None,
    };
    let next = s.next_meaningful(parameter);
    let default = if s.is_punct(next, b"=") {
        // the type only allows null because of the default
        let value = next.and_then(|n| s.next_meaningful(n))?;
        let allows_null = ["null", "?", "mixed"].iter().any(|word| {
            let code = code(s, first, parameter).to_ascii_lowercase();
            code.is_empty() || code.windows(word.len()).any(|w| w == word.as_bytes())
        });
        if s.at(value).value.eq_ignore_ascii_case(b"null") && !allows_null {
            return None;
        }
        Vec::new()
    } else {
        default
    };
    let docblock = (0..start)
        .rev()
        .take_while(|&i| s.at(i).is_trivia())
        .find(|&i| s.kind(i) == Kind::DocComment);
    let docblock = docblock.or_else(|| (start..property).find(|&i| s.kind(i) == Kind::DocComment));
    if docblock.is_some_and(|doc| is_useful(&s.at(doc).value, line_end(s))) {
        return None;
    }
    let assignment = assignment(s, body, parameter)?;
    let property = (docblock.unwrap_or(start).min(start), end);
    // a comment behind the property would go with it
    let next = s.next_non_whitespace(end)?;
    if breaks_between(s, end, next) == 0
        || !has_own_lines(s, property)
        || !has_own_lines(s, assignment)
    {
        return None;
    }
    Some(Promotion {
        property,
        modifiers: s.tokens()[start..=last_modifier].to_vec(),
        default,
        parameter: (first, parameter),
        assignment,
    })
}

fn is_modifier(s: &Stream, i: usize) -> bool {
    s.is_property_modifier(i) || s.is_any_keyword(Some(i), &[b"final", b"abstract"])
}

/// The tokens from start to end without space and comments.
fn code(s: &Stream, start: usize, end: usize) -> Vec<u8> {
    let parts: Vec<&[u8]> = s.tokens()[start..end]
        .iter()
        .filter(|t| !t.is_trivia())
        .map(|t| t.value.as_slice())
        .collect();
    parts.concat()
}

/// " = 1"
fn default_value(s: &Stream, equals: usize, end: usize) -> Vec<Token> {
    let parts: Vec<&[u8]> = s.tokens()[equals + 1..end]
        .iter()
        .map(|t| t.value.as_slice())
        .collect();
    let value = spaces_to_tabs(parts.concat().trim_ascii());
    vec![
        space(),
        punct(b"="),
        space(),
        Token::new(Kind::Ident, value),
    ]
}

/// The doc comment says more than the type.
fn is_useful(doc: &[u8], eol: &[u8]) -> bool {
    let text = doc.strip_prefix(b"/**").unwrap_or(doc);
    let text = text.strip_suffix(b"*/").unwrap_or(text);
    let mut tags: Vec<Vec<u8>> = Vec::new();
    // Slevomat takes other line breaks than those of the file for text
    let head = text.split(|&c| c == b'@').next().unwrap_or(text);
    let is_crlf = |line: &[u8]| line.ends_with(b"\r\n");
    if head
        .split_inclusive(|&c| c == b'\n')
        .any(|line| line.ends_with(b"\n") && is_crlf(line) != is_crlf(eol))
    {
        return true;
    }
    for line in text.split(|&c| c == b'\n') {
        let line = line.trim_ascii();
        let line = line.strip_prefix(b"*").unwrap_or(line).trim_ascii();
        if line.starts_with(b"@") {
            tags.push(line.to_vec());
        } else if let Some(tag) = tags.last_mut() {
            tag.push(b' ');
            tag.extend_from_slice(line);
        } else if !line.is_empty() {
            return true;
        }
    }
    tags.iter().any(|tag| {
        let name = tag
            .iter()
            .position(u8::is_ascii_whitespace)
            .unwrap_or(tag.len());
        let value = tag[name..].trim_ascii();
        let is_var = matches!(&tag[..name], b"@var" | b"@psalm-var" | b"@phpstan-var");
        let Some(end) = parse_types(value, 0).map(|t| t.end).filter(|_| is_var) else {
            return true;
        };
        let mut rest = value[end..].trim_ascii();
        if rest.starts_with(b"$") {
            let end = rest.iter().position(u8::is_ascii_whitespace);
            rest = rest[end.unwrap_or(rest.len())..].trim_ascii();
        }
        !rest.is_empty()
    })
}

/// The statement "$this->name = $name;" that always runs, when the parameter
/// still has its value there.
fn assignment(s: &Stream, body: (usize, usize), parameter: usize) -> Option<(usize, usize)> {
    let name = &s.at(parameter).value;
    let (open, close) = body;
    let is_variable = |i: usize| s.kind(i) == Kind::Variable && s.at(i).value == *name;
    let end_of = |i: usize| {
        let operator = s.next_meaningful(i)?;
        let member = s.next_meaningful(operator)?;
        let equals = s.next_meaningful(member)?;
        let value = s.next_meaningful(equals)?;
        let end = s.next_meaningful(value)?;
        (s.at(i).value == b"$this"
            && s.is_punct(Some(operator), b"->")
            && s.at(member).value == name[1..]
            && s.is_punct(Some(equals), b"=")
            && is_variable(value)
            && s.is_punct(Some(end), b";"))
        .then_some(end)
    };
    let (start, end) = (open + 1..close).find_map(|i| Some((i, end_of(i)?)))?;
    // Slevomat also skips a class in an if
    let always_runs = enclosing_braces(s, start).iter().all(|&brace| {
        let owner = s.brace_owner(brace);
        match brace > open {
            true => s.is_any_keyword(owner, &[b"try", b"finally"]),
            false => !s.is_any_keyword(owner, &[b"if", b"elseif", b"else", b"switch"]),
        }
    });
    if !always_runs || (open..start).any(|i| is_variable(i) && changes(s, i)) {
        return None;
    }
    Some((start, end))
}

fn enclosing_braces(s: &Stream, i: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for j in 0..i {
        if s.is_punct(Some(j), b"{") {
            out.push(j);
        } else if s.is_punct(Some(j), b"}") {
            out.pop();
        }
    }
    out
}

/// The variable at i gets another value.
fn changes(s: &Stream, i: usize) -> bool {
    let next = s.next_meaningful(i);
    let operators: &[&[u8]] = &[
        b"=", b"&=", b"|=", b".=", b"/=", b"-=", b"**=", b"%=", b"*=", b"+=", b"^=", b"<<=",
        b">>=", b"??=", b"=>", b"++", b"--",
    ];
    let before = s.prev_meaningful(i);
    s.is_any_punct(next, operators)
        || s.is_any_punct(before, &[b"++", b"--"])
        || s.is_keyword(before, b"as")
}

/// Nothing else stands on the lines from start to end, but for a comment
/// after the end.
fn has_own_lines(s: &Stream, (start, end): (usize, usize)) -> bool {
    let starts_line = start > 0 && s.at(start - 1).has_newline();
    let next = s.next_meaningful(end);
    starts_line && next.is_some_and(|next| breaks_between(s, end, next) > 0)
}

/// Removes the lines from start to end, and the blank ones after them.
fn remove_lines(s: &mut Stream, (start, end): (usize, usize), with_blank: bool) {
    let mut after = end + 1;
    while line_breaks(&s.at(after).value) == 0 {
        after += 1;
    }
    let v = &s.at(after).value;
    let is_break = |c: &u8| *c == b'\n';
    let at = match with_blank {
        true => v.iter().rposition(is_break),
        false => v.iter().position(is_break),
    };
    let rest = v[at.map_or(0, |at| at + 1)..].to_vec();
    let before = &s.at(start - 1).value;
    let kept = before.iter().rposition(is_break).map_or(0, |at| at + 1);
    let space = [&before[..kept], &rest].concat();
    s.replace_range(start - 1, after, vec![Token::new(Kind::Whitespace, space)]);
}
