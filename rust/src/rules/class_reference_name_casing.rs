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
    // a named argument "f(locale: 1)"
    if s.is_punct(next, b":") && s.is_any_punct(before, &[b"(", b","]) {
        return false;
    }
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
    "__PHP_Incomplete_Class", "AddressInfo", "AllowDynamicProperties", "AppendIterator",
    "ArgumentCountError", "ArithmeticError", "ArrayIterator", "ArrayObject",
    "AssertionError", "Attribute", "BadFunctionCallException", "BadMethodCallException",
    "CachingIterator", "CallbackFilterIterator", "ClosedGeneratorException", "Closure",
    "Collator", "CompileError", "CURLFile", "CurlHandle",
    "CurlMultiHandle", "CurlShareHandle", "CURLStringFile", "DateError",
    "DateException", "DateInterval", "DateInvalidOperationException", "DateInvalidTimeZoneException",
    "DateMalformedIntervalStringException", "DateMalformedPeriodStringException", "DateMalformedStringException", "DateObjectError",
    "DatePeriod", "DateRangeError", "DateTime", "DateTimeImmutable",
    "DateTimeZone", "DeflateContext", "Deprecated", "Directory",
    "DirectoryIterator", "DivisionByZeroError", "DomainException", "DOMAttr",
    "DOMCdataSection", "DOMCharacterData", "DOMComment", "DOMDocument",
    "DOMDocumentFragment", "DOMDocumentType", "DOMElement", "DOMEntity",
    "DOMEntityReference", "DOMException", "DOMImplementation", "DOMNamedNodeMap",
    "DOMNameSpaceNode", "DOMNode", "DOMNodeList", "DOMNotation",
    "DOMProcessingInstruction", "DOMText", "DOMXPath", "EmptyIterator",
    "Error", "ErrorException", "Exception", "FFI",
    "Fiber", "FiberError", "FilesystemIterator", "FilterIterator",
    "finfo", "GdFont", "GdImage", "Generator",
    "GlobIterator", "HashContext", "InfiniteIterator", "InflateContext",
    "InternalIterator", "IntlBreakIterator", "IntlCalendar", "IntlChar",
    "IntlCodePointBreakIterator", "IntlDateFormatter", "IntlDatePatternGenerator", "IntlException",
    "IntlGregorianCalendar", "IntlIterator", "IntlPartsIterator", "IntlRuleBasedBreakIterator",
    "IntlTimeZone", "InvalidArgumentException", "IteratorIterator", "JsonException",
    "LengthException", "LibXMLError", "LimitIterator", "Locale",
    "LogicException", "MessageFormatter", "mimemessage", "MultipleIterator",
    "mysqli", "mysqli_driver", "mysqli_result", "mysqli_sql_exception",
    "mysqli_stmt", "mysqli_warning", "NoRewindIterator", "Normalizer",
    "NumberFormatter", "OpenSSLAsymmetricKey", "OpenSSLCertificate", "OpenSSLCertificateSigningRequest",
    "OutOfBoundsException", "OutOfRangeException", "OverflowException", "Override",
    "ParentIterator", "ParseError", "PDO", "PDOException",
    "PDORow", "PDOStatement", "Phar", "PharData",
    "PharException", "PharFileInfo", "php_user_filter", "PhpToken",
    "PropertyHookType", "RangeException", "RecursiveArrayIterator", "RecursiveCachingIterator",
    "RecursiveCallbackFilterIterator", "RecursiveDirectoryIterator", "RecursiveFilterIterator", "RecursiveIteratorIterator",
    "RecursiveRegexIterator", "RecursiveTreeIterator", "Reflection", "ReflectionAttribute",
    "ReflectionClass", "ReflectionClassConstant", "ReflectionConstant", "ReflectionEnum",
    "ReflectionEnumBackedCase", "ReflectionEnumUnitCase", "ReflectionException", "ReflectionExtension",
    "ReflectionFiber", "ReflectionFunction", "ReflectionFunctionAbstract", "ReflectionGenerator",
    "ReflectionIntersectionType", "ReflectionMethod", "ReflectionNamedType", "ReflectionObject",
    "ReflectionParameter", "ReflectionProperty", "ReflectionReference", "ReflectionType",
    "ReflectionUnionType", "ReflectionZendExtension", "RegexIterator", "RequestParseBodyException",
    "ResourceBundle", "ReturnTypeWillChange", "RoundingMode", "RuntimeException",
    "SensitiveParameter", "SensitiveParameterValue", "SessionHandler", "Shmop",
    "SimpleXMLElement", "SimpleXMLIterator", "SoapClient", "SoapFault",
    "SoapHeader", "SoapParam", "SoapServer", "SoapVar",
    "Socket", "SodiumException", "SplDoublyLinkedList", "SplFileInfo",
    "SplFileObject", "SplFixedArray", "SplHeap", "SplMaxHeap",
    "SplMinHeap", "SplObjectStorage", "SplPriorityQueue", "SplQueue",
    "SplStack", "SplTempFileObject", "Spoofchecker", "SQLite3",
    "SQLite3Exception", "SQLite3Result", "SQLite3Stmt", "stdClass",
    "StreamBucket", "SysvMessageQueue", "SysvSemaphore", "SysvSharedMemory",
    "Transliterator", "TypeError", "UConverter", "UnderflowException",
    "UnexpectedValueException", "UnhandledMatchError", "ValueError", "WeakMap",
    "WeakReference", "XMLParser", "XMLReader", "XMLWriter",
    "XSLTProcessor", "ZipArchive",
];
