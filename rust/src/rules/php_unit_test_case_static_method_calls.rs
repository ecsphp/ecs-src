use crate::calls::punct;
use crate::fixer::{Fixer, SOURCE_BASE};
use crate::json::Value;
use crate::phpunit::{is_own_call, targets, test_bodies};
use crate::stream::Stream;
use crate::token::{Kind, Token};

/// Calls the static methods of a test case with "static::", or as call_type
/// says with "self::" or "$this->".
#[derive(Clone, Default)]
pub struct PhpUnitTestCaseStaticMethodCalls {
    pub call_type: CallType,
    /// The methods called in another way.
    pub methods: Vec<(Vec<u8>, CallType)>,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum CallType {
    #[default]
    Static,
    SelfName,
    This,
}

impl Fixer for PhpUnitTestCaseStaticMethodCalls {
    fn name(&self) -> &'static str {
        r"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"
    }

    fn source_url(&self) -> String {
        format!("{SOURCE_BASE}PhpUnit/PhpUnitTestCaseStaticMethodCallsFixer.php")
    }

    fn priority(&self) -> i32 {
        0
    }

    fn is_risky(&self) -> bool {
        true
    }

    fn with_config(&self, options: &Value) -> Option<Box<dyn Fixer>> {
        let call_type = |value: &Value| match value.as_str()? {
            "static" => Some(CallType::Static),
            "self" => Some(CallType::SelfName),
            "this" => Some(CallType::This),
            _ => None,
        };
        let mut f = self.clone();
        if let Some(call_type) = options.get("call_type").and_then(call_type) {
            f.call_type = call_type;
        }
        if let Some(Value::Object(methods)) = options.get("methods") {
            let methods = methods.iter();
            f.methods = methods
                .filter_map(|(name, value)| Some((name.clone().into_bytes(), call_type(value)?)))
                .collect();
        }
        if options.get("target").is_some() && targets(options, 11, 0) {
            let dynamic = DYNAMIC_METHODS.iter();
            f.methods
                .extend(dynamic.map(|name| (name.to_vec(), CallType::This)));
            if !targets(options, 11, 1) {
                let removed = REMOVED_METHODS.iter();
                f.methods
                    .extend(removed.map(|name| (name.to_vec(), CallType::This)));
            }
        }
        Some(Box::new(f))
    }

    fn fix(&self, s: &mut Stream) -> bool {
        let call_type = self.call_type;
        let mut changed = false;
        for (open, close) in test_bodies(s) {
            let mut i = open;
            while i < close {
                // "$this" does not exist in a static method
                let is_nested = s.is_keyword(Some(i), b"class")
                    || is_lambda(s, i)
                    || call_type == CallType::This && is_static_method(s, i);
                if is_nested {
                    i = block_end(s, i).unwrap_or(close);
                } else if s.kind(i) == Kind::Ident
                    && METHODS.binary_search(&&*s.at(i).value).is_ok()
                {
                    let other = self.methods.iter().find(|(name, _)| *name == s.at(i).value);
                    let call_type = other.map_or(call_type, |(_, call_type)| *call_type);
                    changed |= convert(s, i, call_type).is_some();
                }
                i += 1;
            }
        }
        changed
    }
}

fn is_lambda(s: &Stream, i: usize) -> bool {
    let next = s
        .next_meaningful(i)
        .filter(|_| s.is_keyword(Some(i), b"function"));
    let open = match next {
        Some(and) if s.is_punct(next, b"&") => s.next_meaningful(and),
        _ => next,
    };
    s.is_punct(open, b"(")
}

/// The end of the block or statement that i starts.
fn block_end(s: &Stream, i: usize) -> Option<usize> {
    let end = s.next_punct(i, &[b";", b"{"])?;
    if s.is_punct(Some(end), b"{") {
        return s.match_forward(end);
    }
    Some(end)
}

fn is_static_method(s: &Stream, i: usize) -> bool {
    if !s.is_keyword(Some(i), b"function") {
        return false;
    }
    let mut prev = s.prev_non_whitespace(i);
    while let Some(p) = prev {
        if s.kind(p) == Kind::AttributeEnd {
            prev = s
                .attribute_start_of(p)
                .and_then(|start| s.prev_non_whitespace(start));
        } else if s.kind(p) == Kind::Comment {
            prev = s.prev_non_whitespace(p);
        } else if s.is_keyword(Some(p), b"static") {
            return true;
        } else if s.is_any_keyword(
            Some(p),
            &[
                b"public",
                b"protected",
                b"private",
                b"final",
                b"abstract",
                b"readonly",
            ],
        ) {
            prev = s.prev_non_whitespace(p);
        } else {
            break;
        }
    }
    false
}

fn convert(s: &mut Stream, i: usize, call_type: CallType) -> Option<()> {
    let is_callable = {
        let dots = s.next_meaningful(s.next_meaningful(i)?)?;
        s.is_punct(Some(dots), b"...") && s.is_punct(s.next_meaningful(dots), b")")
    };
    if is_callable || !is_own_call(s, i) {
        return None;
    }
    let operator = s.prev_meaningful(i)?;
    let object = s.prev_meaningful(operator)?;
    let t = s.at(object);
    let (is_converted, operator_value, reference): (bool, &[u8], Token) = match call_type {
        CallType::Static => (
            s.is_keyword(Some(object), b"static"),
            b"::",
            Token::new(Kind::Keyword, b"static"),
        ),
        CallType::SelfName => (
            t.kind == Kind::Ident && t.value.eq_ignore_ascii_case(b"self"),
            b"::",
            Token::new(Kind::Ident, b"self"),
        ),
        CallType::This => (
            t.kind == Kind::Variable && t.value.eq_ignore_ascii_case(b"$this"),
            b"->",
            Token::new(Kind::Variable, b"$this"),
        ),
    };
    if is_converted {
        return None;
    }
    s.set(operator, punct(operator_value));
    s.set(object, reference);
    Some(())
}

/// Not static since PHPUnit 11.
const DYNAMIC_METHODS: &[&[u8]] = &[
    b"any",
    b"atLeast",
    b"atLeastOnce",
    b"atMost",
    b"exactly",
    b"never",
    b"once",
    b"throwException",
];

/// Not static in PHPUnit 11 and gone in 12.
const REMOVED_METHODS: &[&[u8]] = &[
    b"onConsecutiveCalls",
    b"returnArgument",
    b"returnCallback",
    b"returnSelf",
    b"returnValue",
    b"returnValueMap",
];

/// Sorted.
const METHODS: &[&[u8]] = &[
    b"any",
    b"anything",
    b"arrayHasKey",
    b"assertArrayHasKey",
    b"assertArrayIsEqualToArrayIgnoringListOfKeys",
    b"assertArrayIsEqualToArrayOnlyConsideringListOfKeys",
    b"assertArrayIsIdenticalToArrayIgnoringListOfKeys",
    b"assertArrayIsIdenticalToArrayOnlyConsideringListOfKeys",
    b"assertArrayNotHasKey",
    b"assertArraySubset",
    b"assertArraysAreEqual",
    b"assertArraysAreEqualIgnoringOrder",
    b"assertArraysAreIdentical",
    b"assertArraysAreIdenticalIgnoringOrder",
    b"assertArraysHaveEqualValues",
    b"assertArraysHaveEqualValuesIgnoringOrder",
    b"assertArraysHaveIdenticalValues",
    b"assertArraysHaveIdenticalValuesIgnoringOrder",
    b"assertAttributeContains",
    b"assertAttributeContainsOnly",
    b"assertAttributeCount",
    b"assertAttributeEmpty",
    b"assertAttributeEquals",
    b"assertAttributeGreaterThan",
    b"assertAttributeGreaterThanOrEqual",
    b"assertAttributeInstanceOf",
    b"assertAttributeInternalType",
    b"assertAttributeLessThan",
    b"assertAttributeLessThanOrEqual",
    b"assertAttributeNotContains",
    b"assertAttributeNotContainsOnly",
    b"assertAttributeNotCount",
    b"assertAttributeNotEmpty",
    b"assertAttributeNotEquals",
    b"assertAttributeNotInstanceOf",
    b"assertAttributeNotInternalType",
    b"assertAttributeNotSame",
    b"assertAttributeSame",
    b"assertClassHasAttribute",
    b"assertClassHasStaticAttribute",
    b"assertClassNotHasAttribute",
    b"assertClassNotHasStaticAttribute",
    b"assertContains",
    b"assertContainsEquals",
    b"assertContainsNotOnlyArray",
    b"assertContainsNotOnlyBool",
    b"assertContainsNotOnlyCallable",
    b"assertContainsNotOnlyClosedResource",
    b"assertContainsNotOnlyFloat",
    b"assertContainsNotOnlyInstancesOf",
    b"assertContainsNotOnlyInt",
    b"assertContainsNotOnlyIterable",
    b"assertContainsNotOnlyNull",
    b"assertContainsNotOnlyNumeric",
    b"assertContainsNotOnlyObject",
    b"assertContainsNotOnlyResource",
    b"assertContainsNotOnlyScalar",
    b"assertContainsNotOnlyString",
    b"assertContainsOnly",
    b"assertContainsOnlyArray",
    b"assertContainsOnlyBool",
    b"assertContainsOnlyCallable",
    b"assertContainsOnlyClosedResource",
    b"assertContainsOnlyFloat",
    b"assertContainsOnlyInstancesOf",
    b"assertContainsOnlyInt",
    b"assertContainsOnlyIterable",
    b"assertContainsOnlyNull",
    b"assertContainsOnlyNumeric",
    b"assertContainsOnlyObject",
    b"assertContainsOnlyResource",
    b"assertContainsOnlyScalar",
    b"assertContainsOnlyString",
    b"assertCount",
    b"assertDirectoryDoesNotExist",
    b"assertDirectoryExists",
    b"assertDirectoryIsNotReadable",
    b"assertDirectoryIsNotWritable",
    b"assertDirectoryIsReadable",
    b"assertDirectoryIsWritable",
    b"assertDirectoryNotExists",
    b"assertDirectoryNotIsReadable",
    b"assertDirectoryNotIsWritable",
    b"assertDoesNotMatchRegularExpression",
    b"assertEmpty",
    b"assertEqualXMLStructure",
    b"assertEquals",
    b"assertEqualsCanonicalizing",
    b"assertEqualsIgnoringCase",
    b"assertEqualsWithDelta",
    b"assertFalse",
    b"assertFileDoesNotExist",
    b"assertFileEquals",
    b"assertFileEqualsCanonicalizing",
    b"assertFileEqualsFileIgnoringWhitespace",
    b"assertFileEqualsIgnoringCase",
    b"assertFileExists",
    b"assertFileIsNotReadable",
    b"assertFileIsNotWritable",
    b"assertFileIsReadable",
    b"assertFileIsWritable",
    b"assertFileMatchesFormat",
    b"assertFileMatchesFormatFile",
    b"assertFileNotEquals",
    b"assertFileNotEqualsCanonicalizing",
    b"assertFileNotEqualsFileIgnoringWhitespace",
    b"assertFileNotEqualsIgnoringCase",
    b"assertFileNotExists",
    b"assertFileNotIsReadable",
    b"assertFileNotIsWritable",
    b"assertFinite",
    b"assertGreaterThan",
    b"assertGreaterThanOrEqual",
    b"assertInfinite",
    b"assertInstanceOf",
    b"assertInternalType",
    b"assertIsArray",
    b"assertIsBool",
    b"assertIsCallable",
    b"assertIsClosedResource",
    b"assertIsFloat",
    b"assertIsInt",
    b"assertIsIterable",
    b"assertIsList",
    b"assertIsNotArray",
    b"assertIsNotBool",
    b"assertIsNotCallable",
    b"assertIsNotClosedResource",
    b"assertIsNotFloat",
    b"assertIsNotInt",
    b"assertIsNotIterable",
    b"assertIsNotNumeric",
    b"assertIsNotObject",
    b"assertIsNotReadable",
    b"assertIsNotResource",
    b"assertIsNotScalar",
    b"assertIsNotString",
    b"assertIsNotWritable",
    b"assertIsNumeric",
    b"assertIsObject",
    b"assertIsReadable",
    b"assertIsResource",
    b"assertIsScalar",
    b"assertIsString",
    b"assertIsWritable",
    b"assertJson",
    b"assertJsonFileEqualsJsonFile",
    b"assertJsonFileNotEqualsJsonFile",
    b"assertJsonStringEqualsJsonFile",
    b"assertJsonStringEqualsJsonString",
    b"assertJsonStringNotEqualsJsonFile",
    b"assertJsonStringNotEqualsJsonString",
    b"assertLessThan",
    b"assertLessThanOrEqual",
    b"assertMatchesRegularExpression",
    b"assertNan",
    b"assertNotContains",
    b"assertNotContainsEquals",
    b"assertNotContainsOnly",
    b"assertNotCount",
    b"assertNotEmpty",
    b"assertNotEquals",
    b"assertNotEqualsCanonicalizing",
    b"assertNotEqualsIgnoringCase",
    b"assertNotEqualsWithDelta",
    b"assertNotFalse",
    b"assertNotInstanceOf",
    b"assertNotInternalType",
    b"assertNotIsReadable",
    b"assertNotIsWritable",
    b"assertNotNull",
    b"assertNotRegExp",
    b"assertNotSame",
    b"assertNotSameSize",
    b"assertNotTrue",
    b"assertNull",
    b"assertObjectEquals",
    b"assertObjectHasAttribute",
    b"assertObjectHasProperty",
    b"assertObjectNotEquals",
    b"assertObjectNotHasAttribute",
    b"assertObjectNotHasProperty",
    b"assertRegExp",
    b"assertSame",
    b"assertSameSize",
    b"assertStringContainsString",
    b"assertStringContainsStringIgnoringCase",
    b"assertStringContainsStringIgnoringLineEndings",
    b"assertStringEndsNotWith",
    b"assertStringEndsWith",
    b"assertStringEqualsFile",
    b"assertStringEqualsFileCanonicalizing",
    b"assertStringEqualsFileIgnoringCase",
    b"assertStringEqualsFileIgnoringWhitespace",
    b"assertStringEqualsStringIgnoringLineEndings",
    b"assertStringEqualsStringIgnoringWhitespace",
    b"assertStringMatchesFormat",
    b"assertStringMatchesFormatFile",
    b"assertStringNotContainsString",
    b"assertStringNotContainsStringIgnoringCase",
    b"assertStringNotEqualsFile",
    b"assertStringNotEqualsFileCanonicalizing",
    b"assertStringNotEqualsFileIgnoringCase",
    b"assertStringNotEqualsFileIgnoringWhitespace",
    b"assertStringNotEqualsStringIgnoringWhitespace",
    b"assertStringNotMatchesFormat",
    b"assertStringNotMatchesFormatFile",
    b"assertStringStartsNotWith",
    b"assertStringStartsWith",
    b"assertThat",
    b"assertTrue",
    b"assertXmlFileEqualsXmlFile",
    b"assertXmlFileEqualsXmlFileConsideringComments",
    b"assertXmlFileNotEqualsXmlFile",
    b"assertXmlFileNotEqualsXmlFileConsideringComments",
    b"assertXmlStringEqualsXmlFile",
    b"assertXmlStringEqualsXmlFileConsideringComments",
    b"assertXmlStringEqualsXmlString",
    b"assertXmlStringEqualsXmlStringConsideringComments",
    b"assertXmlStringNotEqualsXmlFile",
    b"assertXmlStringNotEqualsXmlFileConsideringComments",
    b"assertXmlStringNotEqualsXmlString",
    b"assertXmlStringNotEqualsXmlStringConsideringComments",
    b"at",
    b"atLeast",
    b"atLeastOnce",
    b"atMost",
    b"attribute",
    b"attributeEqualTo",
    b"callback",
    b"classHasAttribute",
    b"classHasStaticAttribute",
    b"contains",
    b"containsEqual",
    b"containsIdentical",
    b"containsOnly",
    b"containsOnlyArray",
    b"containsOnlyBool",
    b"containsOnlyCallable",
    b"containsOnlyClosedResource",
    b"containsOnlyFloat",
    b"containsOnlyInstancesOf",
    b"containsOnlyInt",
    b"containsOnlyIterable",
    b"containsOnlyNull",
    b"containsOnlyNumeric",
    b"containsOnlyObject",
    b"containsOnlyResource",
    b"containsOnlyScalar",
    b"containsOnlyString",
    b"countOf",
    b"createConfiguredStub",
    b"createStub",
    b"createStubForIntersectionOfInterfaces",
    b"directoryExists",
    b"equalTo",
    b"equalToCanonicalizing",
    b"equalToIgnoringCase",
    b"equalToWithDelta",
    b"exactly",
    b"fail",
    b"fileExists",
    b"getCount",
    b"getObjectAttribute",
    b"getStaticAttribute",
    b"getStubBuilder",
    b"greaterThan",
    b"greaterThanOrEqual",
    b"identicalTo",
    b"isArray",
    b"isBool",
    b"isCallable",
    b"isClosedResource",
    b"isEmpty",
    b"isFalse",
    b"isFinite",
    b"isFloat",
    b"isInfinite",
    b"isInstanceOf",
    b"isInt",
    b"isIterable",
    b"isJson",
    b"isList",
    b"isNan",
    b"isNull",
    b"isNumeric",
    b"isObject",
    b"isReadable",
    b"isResource",
    b"isScalar",
    b"isString",
    b"isTrue",
    b"isType",
    b"isWritable",
    b"lessThan",
    b"lessThanOrEqual",
    b"logicalAnd",
    b"logicalNot",
    b"logicalOr",
    b"logicalXor",
    b"markTestIncomplete",
    b"markTestSkipped",
    b"matches",
    b"matchesRegularExpression",
    b"never",
    b"objectEquals",
    b"objectHasAttribute",
    b"onConsecutiveCalls",
    b"once",
    b"readAttribute",
    b"resetCount",
    b"returnArgument",
    b"returnCallback",
    b"returnSelf",
    b"returnValue",
    b"returnValueMap",
    b"setUpBeforeClass",
    b"stringContains",
    b"stringEndsWith",
    b"stringEqualsStringIgnoringLineEndings",
    b"stringEqualsStringIgnoringWhitespace",
    b"stringStartsWith",
    b"tearDownAfterClass",
    b"throwException",
];
