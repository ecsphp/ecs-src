use crate::fixer::{Fixer, SOURCE_BASE};
use crate::stream::Stream;
use crate::token::Kind;

/// Fixes the casing of a fully qualified built-in class: "\exception" ->
/// "\Exception".
pub struct ClassReferenceNameCasing;

impl Fixer for ClassReferenceNameCasing {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\Casing\ClassReferenceNameCasingFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}Casing/ClassReferenceNameCasingFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let mut changed = false;
        let mut is_global = true;
        let mut imported: Vec<Vec<u8>> = Vec::new();
        for i in 0..s.len() {
            if s.is_keyword(Some(i), b"namespace") && !s.is_punct(s.next_meaningful(i), b"\\") {
                is_global = s.is_punct(s.next_meaningful(i), b"{");
                imported.clear();
            } else if s.is_keyword(Some(i), b"use") && !s.in_class_like_body(i) {
                imported.extend(short_names(s, i));
            }
            if s.kind(i) != Kind::Ident
                || !is_global_class(s, i, is_global)
                || imported
                    .iter()
                    .any(|name| s.at(i).value.eq_ignore_ascii_case(name))
            {
                continue;
            }
            let v = &s.at(i).value;
            if let Some(name) = CLASSES
                .iter()
                .find(|name| name.as_bytes().eq_ignore_ascii_case(v))
                && name.as_bytes() != v
            {
                s.set_value(i, name.as_bytes());
                changed = true;
            }
        }
        changed
    }
}

/// The name at i is all of "\Name" and stands where a class does.
/// The names that the import at i adds.
fn short_names(s: &Stream, i: usize) -> Vec<Vec<u8>> {
    let end = s.next_punct(i, &[b";"]).unwrap_or(s.len());
    (i + 1..end)
        .filter(|&name| s.kind(name) == Kind::Ident)
        .filter(|&name| s.is_any_punct(s.next_meaningful(name), &[b",", b";", b"}"]))
        .map(|name| s.at(name).value.to_vec())
        .collect()
}

fn is_global_class(s: &Stream, i: usize, is_global: bool) -> bool {
    let next = s.next_meaningful(i);
    if s.is_punct(next, b"\\") {
        return false;
    }
    let mut before = s.prev_meaningful(i);
    if let Some(separator) = before.filter(|_| s.is_punct(before, b"\\")) {
        before = s.prev_meaningful(separator);
        if before.is_some_and(|b| s.kind(b) == Kind::Ident) {
            return false;
        }
    } else if !is_global
        || s.is_any_punct(before, &[b"=>", b"::", b"->", b"?->"])
        || s.is_any_keyword(
            before,
            &[
                b"as",
                b"case",
                b"class",
                b"const",
                b"function",
                b"interface",
                b"trait",
                b"enum",
            ],
        )
        || (s.is_keyword(before, b"use") && s.in_class_like_body(i))
    {
        return false;
    }
    let is_any = |i: Option<usize>, values: [&[u8]; 4]| values.iter().any(|v| s.is_punct(i, v));
    // "[\Name]" can hold a constant
    if is_any(before, [b",", b"(", b"[", b"{"]) && is_any(next, [b",", b")", b"]", b"}"]) {
        return false;
    }
    if s.is_keyword(before, b"new") {
        return true;
    }
    !next.map(|n| s.at(n)).is_some_and(|t| {
        t.kind == Kind::CloseTag || matches!(t.value.as_slice(), b"(" | b";" | b"=")
    })
}

/// Classes only, as PHP-CS-Fixer takes get_declared_classes(), so no interfaces.
#[rustfmt::skip]
const CLASSES: &[&str] = &[
    "stdClass", "Closure", "Generator", "Fiber", "WeakMap",
    "WeakReference", "Attribute", "Exception", "ErrorException", "Error",
    "TypeError", "ValueError", "ArgumentCountError", "ArithmeticError", "DivisionByZeroError",
    "UnhandledMatchError", "JsonException", "LogicException", "BadFunctionCallException", "BadMethodCallException",
    "DomainException", "InvalidArgumentException", "LengthException", "OutOfRangeException", "RuntimeException",
    "OutOfBoundsException", "OverflowException", "RangeException", "UnderflowException", "UnexpectedValueException",
    "ArrayObject", "ArrayIterator", "SplStack", "SplQueue", "SplDoublyLinkedList",
    "SplFixedArray", "SplHeap", "SplMinHeap", "SplMaxHeap", "SplPriorityQueue",
    "SplObjectStorage", "SplFileInfo", "SplFileObject", "SplTempFileObject", "DateTime",
    "DateTimeImmutable", "DateInterval", "DatePeriod", "DateTimeZone",
    "ReflectionClass", "ReflectionMethod", "ReflectionProperty", "ReflectionFunction", "ReflectionParameter",
    "ReflectionNamedType", "ReflectionException", "ReflectionEnum",
];
