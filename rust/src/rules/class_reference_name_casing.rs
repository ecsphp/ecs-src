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
        for i in 0..s.len() {
            if s.kind(i) != Kind::Ident || !is_global_class(s, i) {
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
fn is_global_class(s: &Stream, i: usize) -> bool {
    let Some(separator) = s
        .prev_non_whitespace(i)
        .filter(|&p| s.is_punct(Some(p), b"\\"))
    else {
        return false;
    };
    let before = s.prev_non_whitespace(separator);
    let next = s.next_non_whitespace(i);
    if s.is_punct(next, b"\\") || before.is_some_and(|b| s.kind(b) == Kind::Ident) {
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

#[rustfmt::skip]
const CLASSES: &[&str] = &[
    "stdClass", "Closure", "Generator", "Fiber", "WeakMap",
    "WeakReference", "Stringable", "Throwable", "Traversable", "Iterator",
    "IteratorAggregate", "ArrayAccess", "Countable", "JsonSerializable", "UnitEnum",
    "BackedEnum", "Attribute", "Exception", "ErrorException", "Error",
    "TypeError", "ValueError", "ArgumentCountError", "ArithmeticError", "DivisionByZeroError",
    "UnhandledMatchError", "JsonException", "LogicException", "BadFunctionCallException", "BadMethodCallException",
    "DomainException", "InvalidArgumentException", "LengthException", "OutOfRangeException", "RuntimeException",
    "OutOfBoundsException", "OverflowException", "RangeException", "UnderflowException", "UnexpectedValueException",
    "ArrayObject", "ArrayIterator", "SplStack", "SplQueue", "SplDoublyLinkedList",
    "SplFixedArray", "SplHeap", "SplMinHeap", "SplMaxHeap", "SplPriorityQueue",
    "SplObjectStorage", "SplFileInfo", "SplFileObject", "SplTempFileObject", "DateTime",
    "DateTimeImmutable", "DateTimeInterface", "DateInterval", "DatePeriod", "DateTimeZone",
    "ReflectionClass", "ReflectionMethod", "ReflectionProperty", "ReflectionFunction", "ReflectionParameter",
    "ReflectionNamedType", "ReflectionException", "ReflectionEnum",
];
