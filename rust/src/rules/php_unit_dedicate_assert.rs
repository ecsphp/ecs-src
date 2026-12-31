use crate::calls::{arguments, ident, punct, space};
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::lexer::is_integer_literal;
use crate::phpunit::{fix_test_bodies, is_own_call, targets};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Uses an own assertion: "assertTrue(is_null($a))" -> "assertNull($a)".
#[derive(Clone, Default)]
pub struct PhpUnitDedicateAssert {
    /// Functions that the target version of PHPUnit has no assertion for.
    pub kept: Vec<&'static [u8]>,
}

impl Fixer for PhpUnitDedicateAssert {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitDedicateAssertFixer.php")
    }

    fn priority(&self) -> i32 {
        -9
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let mut kept = Vec::new();
        if !targets(options, 3, 5) {
            kept.extend([&[&b"empty"[..]], TYPE_CHECKS].concat());
        }
        if !targets(options, 5, 0) {
            kept.extend([&b"is_infinite"[..], b"is_nan"]);
        }
        if !targets(options, 5, 6) {
            kept.extend([&b"is_dir"[..], b"is_readable", b"is_writable"]);
        }
        if !targets(options, 7, 5) {
            kept.push(b"str_contains");
        }
        Some(Box::new(Self { kept }))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        fix_test_bodies(s, |s, open, close| {
            let mut changed = false;
            for i in (open..close).rev() {
                if s.kind(i) != Kind::Ident || !is_own_call(s, i) {
                    continue;
                }
                let fixed = match s.at(i).value.to_ascii_lowercase().as_slice() {
                    b"asserttrue" => fix_condition(s, i, true, &self.kept),
                    b"assertfalse" => fix_condition(s, i, false, &self.kept),
                    b"assertsame" | b"assertequals" => fix_count(s, i, b"assertCount"),
                    b"assertnotsame" | b"assertnotequals" => fix_count(s, i, b"assertNotCount"),
                    _ => None,
                };
                changed |= fixed.is_some();
            }
            changed
        })
    }
}

/// The assertions for true and false, the number of arguments, and whether the
/// assertion takes them the other way around.
type Assertion = (&'static [u8], &'static [u8], usize, bool);

#[rustfmt::skip]
fn assertion(function: &[u8]) -> Option<Assertion> {
    Some(match function {
        b"array_key_exists" => (b"assertArrayHasKey", b"assertArrayNotHasKey", 2, false),
        b"empty" => (b"assertEmpty", b"assertNotEmpty", 1, false),
        b"file_exists" => (b"assertFileExists", b"assertFileNotExists", 1, false),
        b"is_dir" => (b"assertDirectoryExists", b"assertDirectoryNotExists", 1, false),
        b"is_infinite" => (b"assertInfinite", b"assertFinite", 1, false),
        b"is_nan" => (b"assertNan", b"", 1, false),
        b"is_null" => (b"assertNull", b"assertNotNull", 1, false),
        b"is_readable" => (b"assertIsReadable", b"assertNotIsReadable", 1, false),
        b"is_writable" => (b"assertIsWritable", b"assertNotIsWritable", 1, false),
        b"str_contains" => (b"assertStringContainsString", b"assertStringNotContainsString", 2, true),
        b"str_ends_with" => (b"assertStringEndsWith", b"assertStringEndsNotWith", 2, true),
        b"str_starts_with" => (b"assertStringStartsWith", b"assertStringStartsNotWith", 2, true),
        _ => return None,
    })
}

/// Functions with a type for assertInternalType().
const TYPE_CHECKS: &[&[u8]] = &[
    b"is_array",
    b"is_bool",
    b"is_boolean",
    b"is_callable",
    b"is_double",
    b"is_float",
    b"is_int",
    b"is_integer",
    b"is_long",
    b"is_numeric",
    b"is_object",
    b"is_real",
    b"is_scalar",
    b"is_string",
];

/// A call "[\\]name(...)" that is a whole argument.
struct Call {
    slash: Option<usize>,
    name: usize,
    open: usize,
    close: usize,
}

fn call_at(s: &Stream, start: usize) -> Option<Call> {
    let slash = s.is_punct(Some(start), b"\\").then_some(start);
    let name = slash.map_or(Some(start), |slash| s.next_meaningful(slash))?;
    let open = s
        .next_meaningful(name)
        .filter(|&open| s.is_punct(Some(open), b"("))?;
    let close = s.match_forward(open)?;
    let is_whole = s.is_any_punct(s.next_meaningful(close), &[b")", b","]);
    is_whole.then_some(Call {
        slash,
        name,
        open,
        close,
    })
}

/// The arguments of the call, when none is named or spread.
fn plain_arguments(s: &Stream, call: &Call) -> Option<Vec<(usize, usize)>> {
    let arguments = arguments(s, call.open, call.close);
    let is_plain = arguments.iter().all(|&(start, _)| {
        let first = s.next_meaningful(start - 1);
        let colon = first.and_then(|first| s.next_meaningful(first));
        !s.is_punct(first, b"...") && !colon.is_some_and(|i| s.is_named_argument_colon(i))
    });
    is_plain.then_some(arguments)
}

/// assertTrue() and assertFalse()
fn fix_condition(s: &mut Stream, i: usize, is_true: bool, kept: &[&[u8]]) -> Option<()> {
    let start = s.next_meaningful(s.next_meaningful(i)?)?;
    let is_name = s.kind(start) == Kind::Ident || s.is_keyword(Some(start), b"empty");
    if !is_name && !s.is_punct(Some(start), b"\\") {
        return fix_instanceof(s, i, start, is_true);
    }
    let call = call_at(s, start)?;
    let arguments = plain_arguments(s, &call)?;
    let function = s.at(call.name).value.to_ascii_lowercase();
    if kept.contains(&function.as_slice()) {
        return None;
    }
    if TYPE_CHECKS.contains(&function.as_slice()) && arguments.len() == 1 {
        fix_type(s, i, &call, &function[b"is_".len()..], is_true);
        return Some(());
    }
    let (positive, negative, count, is_swapped) = assertion(&function)?;
    let name = if is_true { positive } else { negative };
    if name.is_empty()
        || arguments.len() != count
        || is_swapped && s.has_comment(call.open, call.close)
    {
        return None;
    }
    s.set_value(i, name);
    unwrap(s, &call);
    if let ([first, second], true) = (&arguments[..], is_swapped) {
        swap(s, *first, *second);
    }
    Some(())
}

fn fix_type(s: &mut Stream, i: usize, call: &Call, name: &[u8], is_true: bool) {
    let assertion: &[u8] = if is_true {
        b"assertInternalType"
    } else {
        b"assertNotInternalType"
    };
    s.set_value(i, assertion);
    let name = [b"'", name, b"'"].concat();
    s.set(call.name, Token::new(Kind::String, name));
    s.set(call.open, punct(b","));
    s.clear_and_merge_space(call.close);
    clear_trailing_comma(s, call.close);
    if s.kind(call.open + 1) != Kind::Whitespace {
        s.insert_at(call.open + 1, space());
    }
    if let Some(slash) = call.slash {
        s.clear_and_merge_space(slash);
    }
}

/// "assertTrue($a instanceof B)" -> "assertInstanceOf(B::class, $a)"
fn fix_instanceof(s: &mut Stream, i: usize, start: usize, is_true: bool) -> Option<()> {
    let is_negated = s.is_punct(Some(start), b"!");
    let variable = if is_negated {
        s.next_meaningful(start)?
    } else {
        start
    };
    let instanceof = s
        .next_meaningful(variable)
        .filter(|&n| s.is_keyword(Some(n), b"instanceof"))?;
    if s.kind(variable) != Kind::Variable {
        return None;
    }
    let is_class_part =
        |i: usize| matches!(s.kind(i), Kind::Ident | Kind::Variable) || s.is_punct(Some(i), b"\\");
    let first = s.next_meaningful(instanceof)?;
    let mut class = vec![s.at(first).clone()];
    let mut end = s.next_meaningful(first)?;
    while is_class_part(end) {
        class.push(s.at(end).clone());
        end = s.next_meaningful(end)?;
    }
    if !s.is_any_punct(Some(end), &[b",", b")"]) || s.has_comment(start, end - 1) {
        return None;
    }
    if class[0].kind != Kind::Variable {
        class.extend([punct(b"::"), ident(b"class")]);
    }
    class.extend([punct(b","), space(), s.at(variable).clone()]);
    s.replace_range(start, end - 1, class);
    let name: &[u8] = if is_true == is_negated {
        b"assertNotInstanceOf"
    } else {
        b"assertInstanceOf"
    };
    s.set_value(i, name);
    Some(())
}

/// "assertSame(1, count($a))" -> "assertCount(1, $a)"
fn fix_count(s: &mut Stream, i: usize, name: &[u8]) -> Option<()> {
    let expected = s.next_meaningful(s.next_meaningful(i)?)?;
    let t = s.at(expected);
    if t.kind != Kind::Variable && !(t.kind == Kind::Number && is_integer_literal(&t.value)) {
        return None;
    }
    let comma = s
        .next_meaningful(expected)
        .filter(|&comma| s.is_punct(Some(comma), b","))?;
    let call = call_at(s, s.next_meaningful(comma)?)?;
    let function = &s.at(call.name).value;
    let is_count =
        function.eq_ignore_ascii_case(b"count") || function.eq_ignore_ascii_case(b"sizeof");
    // a second argument counts the nested items too
    if !is_count || plain_arguments(s, &call)?.len() != 1 {
        return None;
    }
    unwrap(s, &call);
    s.set_value(i, name);
    Some(())
}

/// Leaves only the arguments of the call.
fn unwrap(s: &mut Stream, call: &Call) {
    s.clear_and_merge_space(call.name);
    if let Some(slash) = call.slash {
        s.clear_and_merge_space(slash);
    }
    s.clear_and_merge_space(call.open);
    clear_trailing_comma(s, call.close);
    s.clear_and_merge_space(call.close);
}

fn clear_trailing_comma(s: &mut Stream, close: usize) {
    let Some(comma) = s
        .prev_meaningful(close)
        .filter(|&comma| s.is_punct(Some(comma), b","))
    else {
        return;
    };
    if s.kind(comma + 1) == Kind::Whitespace {
        let v = &s.at(comma + 1).value;
        let blanks = v.iter().take_while(|c| matches!(c, b' ' | b'\t')).count();
        let v = v[blanks..].to_vec();
        s.set_value(comma + 1, v);
    }
    s.clear(comma);
}

fn swap(s: &mut Stream, first: (usize, usize), second: (usize, usize)) {
    let mut new_second = s.tokens()[first.0..=first.1].to_vec();
    if new_second[0].kind != Kind::Whitespace {
        new_second.insert(0, space());
    }
    let mut new_first = s.tokens()[second.0..=second.1].to_vec();
    if new_first[0].kind == Kind::Whitespace {
        new_first.remove(0);
    }
    s.replace_range(second.0, second.1, new_second);
    s.replace_range(first.0, first.1, new_first);
}
