//! Rule options; the expected code and errors come from the PHP rules.

use std::path::Path;

use ecs_rust::ecs_config::read;
use ecs_rust::runner::find_errors;
use ecs_rust::stream::Stream;

fn assert_same(class: &str, options: &str, code: &str, want: &str, errors: &[(usize, &str, &str)]) {
    let class = class.replace('\\', "\\\\");
    let json = format!(r#"{{"rules": [{{"class": "{class}", "config": {options}}}]}}"#);
    let config = read(&json).unwrap();
    assert!(config.ignored_options.is_empty());
    let mut s = Stream::from_source(code.as_bytes());
    for fixer in &config.fixers {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    let fixed = s.render();
    assert_eq!(String::from_utf8_lossy(&fixed), want);
    let found = find_errors(&config.fixers, &fixed, Path::new("a.php"));
    let found: Vec<_> = found
        .iter()
        .map(|e| {
            let code = e.checker.rsplit('.').next().unwrap_or_default();
            (e.line, code, e.message.as_str())
        })
        .collect();
    assert_eq!(found, errors);
}

const CODE_1: &str = r#"<?php
function a($b)
{
    if ($b) {
        while ($b) {
            if ($b && $c) {
            }
        }
    }
}
"#;

const CODE_2: &str = r#"<?php
function someHTTPCall() {}
class A { function getURLName() {} }
"#;

const CODE_3: &str = r#"<?php
$a = @file($b, $c);
@$d;
"#;

const CODE_4: &str = r#"<?php
function a() {
    return function () {
        return 1;
    };
}
function b()
{
    return function ()
    {
        return 1;
    };
}
"#;

const CODE_5: &str = r#"<?php
function a(Foo $a, ?Bar $b, int|string $c, $d, Other &$e, #[X] Baz ...$f) { return 1; }
"#;

const CODE_6: &str = r#"<?php
if ($a) foo();
"#;

const CODE_7: &str = r#"<?php
if ($a) {
// c
$b = 1;
    /** d */
  foo();
}
"#;

const CODE_8: &str = r#"<?php
class A
{
    /**
     * @param int $a A.
     * @param string $bcd B.
     */
    public function a($a, $bcd) {}

    /**
     * {@inheritdoc}
     *
     * @param int $a A.
     * @param string $bcd B.
     */
    protected function b($a, $bcd) {}

    /**
     * @param int $a A.
     * @param string $bcd B.
     */
    private function c($a, $bcd) {}
}
"#;

const CODE_9: &str = r#"<?php
if ($a) { // c
    b();
} else { // d
    c();
}
function a() // e
{
}
"#;

const CODE_10: &str = r#"<?php
// $a = 1;
// some words about $b in here
"#;

const CODE_11: &str = r#"<?php
function a()
{
    $a = 1;   
   


    $b = 2;
}
"#;

const CODE_12: &str = r#"<?php
namespace App;
use A\B\Foo;
use A\B\Bar as BarAlias;
use A\Sub;

#[Foo]
#[BarAlias(3)]
#[Sub\Deep]
#[Local]
#[\Glob]
class B {
    #[Foo, BarAlias, Local]
    public $a;
    #[Local, Sub\Deep(1), /* c */ Foo()]
    function x(#[Foo] #[BarAlias] $p) {}
}
"#;

const CODE_13: &str = r#"<?php
#[Foo]
#[Bar()]
#[Baz(1)]
#[A, B(), C(2), D]
#[\Ns\E, Ns\F ()]
#[
    G,
    H(),
]
class X
{
    #[Z, Y] #[W()]
    public function m(#[SensitiveParameter] $p, #[Q()] $r) {}
}
"#;

const CODE_14: &str = r#"<?php
/**
 * @internal
 */
class A {}
/**
 * @custom
 */
class B {}
/**
 * @internal
 * @not-fix
 */
class C {}
/**
 * @Custom
 * @internal
 */
class E {}
/**
 * @custom
 * @not-fix
 */
class F {}
/**
 * @api
 */
class G {}
/**
 * @internal
 * @final
 */
class H {}
#[Internal]
class D {}
#[Custom]
class I {}
class J {}
"#;

const CODE_15: &str = r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        $this->assertSame(1, count($a));
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#;

const CODE_16: &str = r#"<?php

/*
 * Copyright 2019 Foo
 */

class A {}
"#;

const CODE_17: &str = r#"<?php

declare(strict_types=1);

/**
 * copyright 2020 Foo
 *
 * x
 */
class A {}
"#;

#[test]
fn cyclomatic_complexity_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Metrics\CyclomaticComplexitySniff"#,
        r#"{"absoluteComplexity": 3}"#,
        CODE_1,
        CODE_1,
        &[(
            2,
            "MaxExceeded",
            "Function's cyclomatic complexity (4) exceeds allowed maximum of 3",
        )],
    );
}

#[test]
fn cyclomatic_complexity_2() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Metrics\CyclomaticComplexitySniff"#,
        r#"{"complexity": 1}"#,
        CODE_1,
        CODE_1,
        &[],
    );
}

#[test]
fn nesting_level_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Metrics\NestingLevelSniff"#,
        r#"{"absoluteNestingLevel": 2}"#,
        CODE_1,
        CODE_1,
        &[(
            2,
            "MaxExceeded",
            "Function's nesting level (3) exceeds allowed maximum of 2",
        )],
    );
}

#[test]
fn nesting_level_2() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Metrics\NestingLevelSniff"#,
        r#"{"nestingLevel": 1}"#,
        CODE_1,
        CODE_1,
        &[],
    );
}

#[test]
fn camel_caps_function_name_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\NamingConventions\CamelCapsFunctionNameSniff"#,
        r#"{"strict": false}"#,
        CODE_2,
        CODE_2,
        &[],
    );
}

#[test]
fn no_silenced_errors_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\PHP\NoSilencedErrorsSniff"#,
        r#"{"error": true}"#,
        CODE_3,
        CODE_3,
        &[
            (
                2,
                "Forbidden",
                "Silencing errors is forbidden; found: @file($b...",
            ),
            (
                3,
                "Forbidden",
                "Silencing errors is forbidden; found: @$d...",
            ),
        ],
    );
}

#[test]
fn bsd_allman_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceBsdAllmanSniff"#,
        r#"{"checkClosures": true}"#,
        CODE_4,
        r#"<?php
function a()
{
    return function ()
    {
        return 1;
    };
}
function b()
{
    return function ()
    {
        return 1;
    };
}
"#,
        &[],
    );
}

#[test]
fn bsd_allman_2() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceBsdAllmanSniff"#,
        r#"{"checkFunctions": false, "checkClosures": true}"#,
        CODE_4,
        r#"<?php
function a() {
    return function ()
    {
        return 1;
    };
}
function b()
{
    return function ()
    {
        return 1;
    };
}
"#,
        &[],
    );
}

#[test]
fn kernighan_ritchie_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceKernighanRitchieSniff"#,
        r#"{"checkClosures": true}"#,
        CODE_4,
        r#"<?php
function a() {
    return function () {
        return 1;
    };
}
function b() {
    return function () {
        return 1;
    };
}
"#,
        &[],
    );
}

#[test]
fn kernighan_ritchie_2() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\Functions\OpeningFunctionBraceKernighanRitchieSniff"#,
        r#"{"checkFunctions": false, "checkClosures": true}"#,
        CODE_4,
        r#"<?php
function a() {
    return function () {
        return 1;
    };
}
function b()
{
    return function () {
        return 1;
    };
}
"#,
        &[],
    );
}

#[test]
fn unused_function_parameter_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\UnusedFunctionParameterSniff"#,
        r#"{"ignoreTypeHints": ["Foo", "?Bar", "int|string"]}"#,
        CODE_5,
        CODE_5,
        &[
            (
                2,
                "FoundAfterLastUsed",
                "The method parameter $d is never used",
            ),
            (
                2,
                "FoundAfterLastUsed",
                "The method parameter $e is never used",
            ),
            (
                2,
                "FoundAfterLastUsed",
                "The method parameter $f is never used",
            ),
        ],
    );
}

#[test]
fn unused_function_parameter_2() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\CodeAnalysis\UnusedFunctionParameterSniff"#,
        r#"{"ignoreTypeHints": ["Other", "Baz"]}"#,
        CODE_5,
        CODE_5,
        &[
            (
                2,
                "FoundAfterLastUsed",
                "The method parameter $a is never used",
            ),
            (
                2,
                "FoundAfterLastUsed",
                "The method parameter $b is never used",
            ),
            (
                2,
                "FoundAfterLastUsed",
                "The method parameter $c is never used",
            ),
            (
                2,
                "FoundAfterLastUsed",
                "The method parameter $d is never used",
            ),
        ],
    );
}

#[test]
fn inline_control_structure_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\ControlStructures\InlineControlStructureSniff"#,
        r#"{"error": false}"#,
        CODE_6,
        CODE_6,
        &[],
    );
}

#[test]
fn scope_indent_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\ScopeIndentSniff"#,
        r#"{"ignoreIndentationTokens": ["T_COMMENT"]}"#,
        CODE_7,
        r#"<?php
if ($a) {
// c
    $b = 1;
    /** d */
    foo();
}
"#,
        &[],
    );
}

#[test]
fn scope_indent_2() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Generic\Sniffs\WhiteSpace\ScopeIndentSniff"#,
        r#"{"ignoreIndentationTokens": ["T_VARIABLE", "T_DOC_COMMENT_OPEN_TAG"]}"#,
        CODE_7,
        r#"<?php
if ($a) {
    // c
$b = 1;
    /** d */
    foo();
}
"#,
        &[],
    );
}

#[test]
fn pear_function_comment_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\FunctionCommentSniff"#,
        r#"{"minimumVisibility": "public"}"#,
        CODE_8,
        r#"<?php
class A
{
    /**
     * @param int    $a   A.
     * @param string $bcd B.
     */
    public function a($a, $bcd) {}

    /**
     * {@inheritdoc}
     *
     * @param int $a A.
     * @param string $bcd B.
     */
    protected function b($a, $bcd) {}

    /**
     * @param int $a A.
     * @param string $bcd B.
     */
    private function c($a, $bcd) {}
}
"#,
        &[(
            7,
            "MissingReturn",
            "Missing @return tag in function comment",
        )],
    );
}

#[test]
fn pear_function_comment_2() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\FunctionCommentSniff"#,
        r#"{"minimumVisibility": "protected"}"#,
        CODE_8,
        r#"<?php
class A
{
    /**
     * @param int    $a   A.
     * @param string $bcd B.
     */
    public function a($a, $bcd) {}

    /**
     * {@inheritdoc}
     *
     * @param int    $a   A.
     * @param string $bcd B.
     */
    protected function b($a, $bcd) {}

    /**
     * @param int $a A.
     * @param string $bcd B.
     */
    private function c($a, $bcd) {}
}
"#,
        &[
            (
                7,
                "MissingReturn",
                "Missing @return tag in function comment",
            ),
            (
                15,
                "MissingReturn",
                "Missing @return tag in function comment",
            ),
        ],
    );
}

#[test]
fn pear_function_comment_3() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\PEAR\Sniffs\Commenting\FunctionCommentSniff"#,
        r#"{"specialMethods": ["a", "b"]}"#,
        CODE_8,
        r#"<?php
class A
{
    /**
     * @param int    $a   A.
     * @param string $bcd B.
     */
    public function a($a, $bcd) {}

    /**
     * {@inheritdoc}
     *
     * @param int    $a   A.
     * @param string $bcd B.
     */
    protected function b($a, $bcd) {}

    /**
     * @param int    $a   A.
     * @param string $bcd B.
     */
    private function c($a, $bcd) {}
}
"#,
        &[(
            21,
            "MissingReturn",
            "Missing @return tag in function comment",
        )],
    );
}

#[test]
fn squiz_function_comment_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\FunctionCommentSniff"#,
        r#"{"minimumVisibility": "protected"}"#,
        CODE_8,
        r#"<?php
class A
{
    /**
     * @param integer $a   A.
     * @param string  $bcd B.
     */
    public function a($a, $bcd) {}

    /**
     * {@inheritdoc}
     *
     * @param integer $a   A.
     * @param string  $bcd B.
     */
    protected function b($a, $bcd) {}

    /**
     * @param int $a A.
     * @param string $bcd B.
     */
    private function c($a, $bcd) {}
}
"#,
        &[
            (
                7,
                "MissingReturn",
                "Missing @return tag in function comment",
            ),
            (
                8,
                "ScalarTypeHintMissing",
                "Type hint \"int\" missing for $a",
            ),
            (
                8,
                "ScalarTypeHintMissing",
                "Type hint \"string\" missing for $bcd",
            ),
            (
                15,
                "MissingReturn",
                "Missing @return tag in function comment",
            ),
            (
                16,
                "ScalarTypeHintMissing",
                "Type hint \"int\" missing for $a",
            ),
            (
                16,
                "ScalarTypeHintMissing",
                "Type hint \"string\" missing for $bcd",
            ),
        ],
    );
}

#[test]
fn squiz_function_comment_2() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\FunctionCommentSniff"#,
        r#"{"skipIfInheritdoc": true}"#,
        CODE_8,
        r#"<?php
class A
{
    /**
     * @param integer $a   A.
     * @param string  $bcd B.
     */
    public function a($a, $bcd) {}

    /**
     * {@inheritdoc}
     *
     * @param int $a A.
     * @param string $bcd B.
     */
    protected function b($a, $bcd) {}

    /**
     * @param integer $a   A.
     * @param string  $bcd B.
     */
    private function c($a, $bcd) {}
}
"#,
        &[
            (
                7,
                "MissingReturn",
                "Missing @return tag in function comment",
            ),
            (
                8,
                "ScalarTypeHintMissing",
                "Type hint \"int\" missing for $a",
            ),
            (
                8,
                "ScalarTypeHintMissing",
                "Type hint \"string\" missing for $bcd",
            ),
            (
                21,
                "MissingReturn",
                "Missing @return tag in function comment",
            ),
            (
                22,
                "ScalarTypeHintMissing",
                "Type hint \"int\" missing for $a",
            ),
            (
                22,
                "ScalarTypeHintMissing",
                "Type hint \"string\" missing for $bcd",
            ),
        ],
    );
}

#[test]
fn squiz_function_comment_3() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\Commenting\FunctionCommentSniff"#,
        r#"{"skipIfInheritdoc": true, "specialMethods": ["c"]}"#,
        CODE_8,
        r#"<?php
class A
{
    /**
     * @param integer $a   A.
     * @param string  $bcd B.
     */
    public function a($a, $bcd) {}

    /**
     * {@inheritdoc}
     *
     * @param int $a A.
     * @param string $bcd B.
     */
    protected function b($a, $bcd) {}

    /**
     * @param integer $a   A.
     * @param string  $bcd B.
     */
    private function c($a, $bcd) {}
}
"#,
        &[
            (
                7,
                "MissingReturn",
                "Missing @return tag in function comment",
            ),
            (
                8,
                "ScalarTypeHintMissing",
                "Type hint \"int\" missing for $a",
            ),
            (
                8,
                "ScalarTypeHintMissing",
                "Type hint \"string\" missing for $bcd",
            ),
            (
                22,
                "ScalarTypeHintMissing",
                "Type hint \"int\" missing for $a",
            ),
            (
                22,
                "ScalarTypeHintMissing",
                "Type hint \"string\" missing for $bcd",
            ),
        ],
    );
}

#[test]
fn pear_control_signature_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\PEAR\Sniffs\ControlStructures\ControlSignatureSniff"#,
        r#"{"ignoreComments": false}"#,
        CODE_9,
        CODE_9,
        &[
            (
                2,
                "Found",
                "Expected \"if (...) {\\n\"; found \"if (...) { // c\\n\"",
            ),
            (
                4,
                "Found",
                "Expected \"} else {\\n\"; found \"} else { // d\\n\"",
            ),
        ],
    );
}

#[test]
fn squiz_function_declaration_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\Functions\FunctionDeclarationSniff"#,
        r#"{"ignoreComments": true}"#,
        CODE_9,
        CODE_9,
        &[],
    );
}

#[test]
fn commented_out_code_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\CommentedOutCodeSniff"#,
        r#"{"maxPercentage": 10}"#,
        CODE_10,
        CODE_10,
        &[(
            2,
            "Found",
            "This comment is 23% valid code; is this commented out code?",
        )],
    );
}

#[test]
fn commented_out_code_2() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\PHP\CommentedOutCodeSniff"#,
        r#"{"maxPercentage": 100}"#,
        CODE_10,
        CODE_10,
        &[],
    );
}

#[test]
fn superfluous_whitespace_1() {
    assert_same(
        r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\SuperfluousWhitespaceSniff"#,
        r#"{"ignoreBlankLines": true}"#,
        CODE_11,
        r#"<?php
function a()
{
    $a = 1;
   


    $b = 2;
}
"#,
        &[],
    );
}

#[test]
fn ordered_attributes_1() {
    assert_same(
        r#"PhpCsFixer\Fixer\AttributeNotation\OrderedAttributesFixer"#,
        r#"{"order": {"A\\B\\Bar": 0, "A\\Sub\\Deep": 1, "A\\B\\Foo": 2}, "sort_algorithm": "custom"}"#,
        CODE_12,
        r#"<?php
namespace App;
use A\B\Foo;
use A\B\Bar as BarAlias;
use A\Sub;

#[BarAlias(3)]
#[Sub\Deep]
#[Foo]
#[Local]
#[\Glob]
class B {
    #[ BarAlias,Foo, Local]
    public $a;
    #[ Sub\Deep(1), /* c */ Foo(),Local]
    function x(#[BarAlias] #[Foo] $p) {}
}
"#,
        &[],
    );
}

#[test]
fn ordered_attributes_2() {
    assert_same(
        r#"PhpCsFixer\Fixer\AttributeNotation\OrderedAttributesFixer"#,
        r#"{"order": {"App\\Local": 0, "Glob": 1}, "sort_algorithm": "custom"}"#,
        CODE_12,
        r#"<?php
namespace App;
use A\B\Foo;
use A\B\Bar as BarAlias;
use A\Sub;

#[Local]
#[\Glob]
#[Foo]
#[BarAlias(3)]
#[Sub\Deep]
class B {
    #[ Local,Foo, BarAlias]
    public $a;
    #[Local, Sub\Deep(1), /* c */ Foo()]
    function x(#[Foo] #[BarAlias] $p) {}
}
"#,
        &[],
    );
}

#[test]
fn ordered_attributes_3() {
    assert_same(
        r#"PhpCsFixer\Fixer\AttributeNotation\OrderedAttributesFixer"#,
        r#"{"order": {"H": 0, "D": 1, "Ns\\F": 2, "Bar": 3}, "sort_algorithm": "custom"}"#,
        CODE_13,
        r#"<?php
#[
    H(),
    G,
]
#[ D,A, B(), C(2)]
#[ Ns\F (),\Ns\E]
#[Bar()]
#[Foo]
#[Baz(1)]
class X
{
    #[Z, Y] #[W()]
    public function m(#[SensitiveParameter] $p, #[Q()] $r) {}
}
"#,
        &[],
    );
}

#[test]
fn final_internal_class_1() {
    assert_same(
        r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
        r#"{"include": {"custom": true}}"#,
        CODE_14,
        r#"<?php
/**
 * @internal
 */
class A {}
/**
 * @custom
 */
final class B {}
/**
 * @internal
 * @not-fix
 */
class C {}
/**
 * @Custom
 * @internal
 */
final class E {}
/**
 * @custom
 * @not-fix
 */
final class F {}
/**
 * @api
 */
class G {}
/**
 * @internal
 * @final
 */
class H {}
#[Internal]
class D {}
#[Custom]
final class I {}
class J {}
"#,
        &[],
    );
}

#[test]
fn final_internal_class_2() {
    assert_same(
        r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
        r#"{"exclude": {"not-fix": true}, "include": {"custom": true}}"#,
        CODE_14,
        r#"<?php
/**
 * @internal
 */
class A {}
/**
 * @custom
 */
final class B {}
/**
 * @internal
 * @not-fix
 */
class C {}
/**
 * @Custom
 * @internal
 */
final class E {}
/**
 * @custom
 * @not-fix
 */
class F {}
/**
 * @api
 */
class G {}
/**
 * @internal
 * @final
 */
class H {}
#[Internal]
class D {}
#[Custom]
final class I {}
class J {}
"#,
        &[],
    );
}

#[test]
fn final_internal_class_3() {
    assert_same(
        r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
        r#"{"include": {"custom": true}, "annotation_include": ["@custom"]}"#,
        CODE_14,
        r#"<?php
/**
 * @internal
 */
class A {}
/**
 * @custom
 */
final class B {}
/**
 * @internal
 * @not-fix
 */
class C {}
/**
 * @Custom
 * @internal
 */
final class E {}
/**
 * @custom
 * @not-fix
 */
final class F {}
/**
 * @api
 */
class G {}
/**
 * @internal
 * @final
 */
class H {}
#[Internal]
class D {}
#[Custom]
class I {}
class J {}
"#,
        &[],
    );
}

#[test]
fn final_internal_class_4() {
    assert_same(
        r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
        r#"{"exclude": {"not-fix": true}, "annotation_exclude": ["@not-fix"]}"#,
        CODE_14,
        r#"<?php
/**
 * @internal
 */
final class A {}
/**
 * @custom
 */
class B {}
/**
 * @internal
 * @not-fix
 */
class C {}
/**
 * @Custom
 * @internal
 */
final class E {}
/**
 * @custom
 * @not-fix
 */
class F {}
/**
 * @api
 */
class G {}
/**
 * @internal
 * @final
 */
final class H {}
#[Internal]
class D {}
#[Custom]
class I {}
class J {}
"#,
        &[],
    );
}

#[test]
fn final_internal_class_5() {
    assert_same(
        r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
        r#"{"exclude": {"not-fix": true}, "annotation_include": ["@internal"], "annotation_exclude": ["@not-fix"]}"#,
        CODE_14,
        r#"<?php
/**
 * @internal
 */
final class A {}
/**
 * @custom
 */
class B {}
/**
 * @internal
 * @not-fix
 */
class C {}
/**
 * @Custom
 * @internal
 */
final class E {}
/**
 * @custom
 * @not-fix
 */
class F {}
/**
 * @api
 */
class G {}
/**
 * @internal
 * @final
 */
final class H {}
#[Internal]
class D {}
#[Custom]
class I {}
class J {}
"#,
        &[],
    );
}

#[test]
fn final_internal_class_6() {
    assert_same(
        r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
        r#"{"consider_absent_docblock_as_internal_class": true, "include": {"internal": true}}"#,
        CODE_14,
        r#"<?php
/**
 * @internal
 */
final class A {}
/**
 * @custom
 */
class B {}
/**
 * @internal
 * @not-fix
 */
final class C {}
/**
 * @Custom
 * @internal
 */
final class E {}
/**
 * @custom
 * @not-fix
 */
class F {}
/**
 * @api
 */
class G {}
/**
 * @internal
 * @final
 */
class H {}
#[Internal]
final class D {}
#[Custom]
class I {}
final class J {}
"#,
        &[],
    );
}

#[test]
fn php_unit_no_expectation_annotation_1() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitNoExpectationAnnotationFixer"#,
        r#"{"use_class_const": false}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     */
    function testAaa() {
        $this->setExpectedExceptionRegExp('FooException', '/foo.*$/', 123);
 aaa(); }

    /** */
    function testB() {
        $this->setExpectedException('Ns\Bar');
 b(); }

    /**
     */
    function testC() {
        $this->setExpectedException('Bar', 'hey');
 b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        $this->assertSame(1, count($a));
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_no_expectation_annotation_2() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitNoExpectationAnnotationFixer"#,
        r#"{"target": "3.2"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** */
    function testB() {
        $this->setExpectedException(\Ns\Bar::class);
 b(); }

    /**
     */
    function testC() {
        $this->setExpectedException(\Bar::class, 'hey');
 b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        $this->assertSame(1, count($a));
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_no_expectation_annotation_3() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitNoExpectationAnnotationFixer"#,
        r#"{"target": "4.3"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     */
    function testAaa() {
        $this->setExpectedExceptionRegExp(\FooException::class, '/foo.*$/', 123);
 aaa(); }

    /** */
    function testB() {
        $this->setExpectedException(\Ns\Bar::class);
 b(); }

    /**
     */
    function testC() {
        $this->setExpectedException(\Bar::class, 'hey');
 b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        $this->assertSame(1, count($a));
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_no_expectation_annotation_4() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitNoExpectationAnnotationFixer"#,
        r#"{"target": "newest"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     */
    function testAaa() {
        $this->setExpectedExceptionRegExp(\FooException::class, '/foo.*$/', 123);
 aaa(); }

    /** */
    function testB() {
        $this->setExpectedException(\Ns\Bar::class);
 b(); }

    /**
     */
    function testC() {
        $this->setExpectedException(\Bar::class, 'hey');
 b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        $this->assertSame(1, count($a));
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_expectation_1() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitExpectationFixer"#,
        r#"{"target": "5.2"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->expectException('RuntimeException');
        $this->expectExceptionMessage('Msg');
        $this->expectExceptionCode(123);
        $this->expectException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        $this->assertSame(1, count($a));
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_expectation_2() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitExpectationFixer"#,
        r#"{"target": "5.6"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->expectException('RuntimeException');
        $this->expectExceptionMessage('Msg');
        $this->expectExceptionCode(123);
        $this->expectException(Foo::class);
        $this->expectException('RuntimeException');
        $this->expectExceptionMessageRegExp('/Msg.*/');
        $this->expectExceptionCode(123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        $this->assertSame(1, count($a));
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_expectation_3() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitExpectationFixer"#,
        r#"{"target": "8.4"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->expectException('RuntimeException');
        $this->expectExceptionMessage('Msg');
        $this->expectExceptionCode(123);
        $this->expectException(Foo::class);
        $this->expectException('RuntimeException');
        $this->expectExceptionMessageMatches('/Msg.*/');
        $this->expectExceptionCode(123);
        $this->expectExceptionMessageMatches('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        $this->assertSame(1, count($a));
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_expectation_4() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitExpectationFixer"#,
        r#"{"target": "newest"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->expectException('RuntimeException');
        $this->expectExceptionMessage('Msg');
        $this->expectExceptionCode(123);
        $this->expectException(Foo::class);
        $this->expectException('RuntimeException');
        $this->expectExceptionMessageMatches('/Msg.*/');
        $this->expectExceptionCode(123);
        $this->expectExceptionMessageMatches('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        $this->assertSame(1, count($a));
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_dedicate_assert_1() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertFixer"#,
        r#"{"target": "3.0"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertNull($a);
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertFileExists($a);
        $this->assertArrayHasKey('a', $a);
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertStringStartsWith('b', $a);
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertInstanceOf(B::class, $a);
        $this->assertCount(1, $a);
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_dedicate_assert_2() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertFixer"#,
        r#"{"target": "3.5"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertInternalType('array', $a);
        $this->assertInternalType('float', $a);
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertNull($a);
        $this->assertEmpty($a);
        $this->assertNotEmpty($a);
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertFileExists($a);
        $this->assertArrayHasKey('a', $a);
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertStringStartsWith('b', $a);
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertInstanceOf(B::class, $a);
        $this->assertCount(1, $a);
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_dedicate_assert_3() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertFixer"#,
        r#"{"target": "5.0"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertInternalType('array', $a);
        $this->assertInternalType('float', $a);
        $this->assertNan($a);
        $this->assertInfinite($a);
        $this->assertNull($a);
        $this->assertEmpty($a);
        $this->assertNotEmpty($a);
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertFileExists($a);
        $this->assertArrayHasKey('a', $a);
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertStringStartsWith('b', $a);
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertInstanceOf(B::class, $a);
        $this->assertCount(1, $a);
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_dedicate_assert_4() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertFixer"#,
        r#"{"target": "5.6"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertInternalType('array', $a);
        $this->assertInternalType('float', $a);
        $this->assertNan($a);
        $this->assertInfinite($a);
        $this->assertNull($a);
        $this->assertEmpty($a);
        $this->assertNotEmpty($a);
        $this->assertDirectoryExists($a);
        $this->assertNotIsReadable($a);
        $this->assertFileExists($a);
        $this->assertArrayHasKey('a', $a);
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertStringStartsWith('b', $a);
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertInstanceOf(B::class, $a);
        $this->assertCount(1, $a);
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_dedicate_assert_5() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertFixer"#,
        r#"{"target": "newest"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertInternalType('array', $a);
        $this->assertInternalType('float', $a);
        $this->assertNan($a);
        $this->assertInfinite($a);
        $this->assertNull($a);
        $this->assertEmpty($a);
        $this->assertNotEmpty($a);
        $this->assertDirectoryExists($a);
        $this->assertNotIsReadable($a);
        $this->assertFileExists($a);
        $this->assertArrayHasKey('a', $a);
        $this->assertStringContainsString('b', $a);
        $this->assertStringStartsWith('b', $a);
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertInstanceOf(B::class, $a);
        $this->assertCount(1, $a);
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_dedicate_assert_internal_type_1() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertInternalTypeFixer"#,
        r#"{"target": "7.5"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        $this->assertSame(1, count($a));
        $this->assertIsArray($a);
        $this->assertNotNull($a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_dedicate_assert_internal_type_2() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertInternalTypeFixer"#,
        r#"{"target": "newest"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        $this->assertSame(1, count($a));
        $this->assertIsArray($a);
        $this->assertNotNull($a);
        self::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); self::once(); static::any();
        self::returnValue(1); static::onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_test_case_static_method_calls_1() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"#,
        r#"{"methods": {"assertTrue": "this", "fail": "static"}}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        static::assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        static::assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        static::assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        static::assertSame(1, count($a));
        static::assertInternalType('array', $a);
        static::assertNotInternalType("null", $a);
        static::assertSame(1, 2);
        $this->assertTrue(false);
        static::once(); static::once(); static::any();
        static::returnValue(1); static::onConsecutiveCalls(1); static::returnSelf();
        static::createStub(A::class); static::fail();
    }
    static function helper() { static::once(); $this->assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_test_case_static_method_calls_2() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"#,
        r#"{"call_type": "this", "methods": {"assertSame": "self"}}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        $this->assertTrue(is_array($a));
        $this->assertTrue(is_float($a));
        $this->assertTrue(is_nan($a));
        $this->assertTrue(is_infinite($a));
        $this->assertTrue(is_null($a));
        $this->assertTrue(empty($a));
        $this->assertFalse(empty($a));
        $this->assertTrue(is_dir($a));
        $this->assertFalse(is_readable($a));
        $this->assertTrue(file_exists($a));
        $this->assertTrue(array_key_exists('a', $a));
        $this->assertTrue(str_contains($a, 'b'));
        $this->assertTrue(str_starts_with($a, 'b'));
        $this->assertFalse(!str_ends_with($a, 'b'));
        $this->assertTrue($a instanceof B);
        self::assertSame(1, count($a));
        $this->assertInternalType('array', $a);
        $this->assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        $this->assertTrue(false);
        $this->once(); $this->once(); $this->any();
        $this->returnValue(1); $this->onConsecutiveCalls(1); $this->returnSelf();
        $this->createStub(A::class); $this->fail();
    }
    static function helper() { self::once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_test_case_static_method_calls_3() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"#,
        r#"{"call_type": "self", "target": "10.0"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        self::assertTrue(is_array($a));
        self::assertTrue(is_float($a));
        self::assertTrue(is_nan($a));
        self::assertTrue(is_infinite($a));
        self::assertTrue(is_null($a));
        self::assertTrue(empty($a));
        self::assertFalse(empty($a));
        self::assertTrue(is_dir($a));
        self::assertFalse(is_readable($a));
        self::assertTrue(file_exists($a));
        self::assertTrue(array_key_exists('a', $a));
        self::assertTrue(str_contains($a, 'b'));
        self::assertTrue(str_starts_with($a, 'b'));
        self::assertFalse(!str_ends_with($a, 'b'));
        self::assertTrue($a instanceof B);
        self::assertSame(1, count($a));
        self::assertInternalType('array', $a);
        self::assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        self::assertTrue(false);
        self::once(); self::once(); self::any();
        self::returnValue(1); self::onConsecutiveCalls(1); self::returnSelf();
        self::createStub(A::class); self::fail();
    }
    static function helper() { self::once(); self::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_test_case_static_method_calls_4() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"#,
        r#"{"call_type": "self", "methods": {"any": "this", "atLeast": "this", "atLeastOnce": "this", "atMost": "this", "exactly": "this", "never": "this", "once": "this", "throwException": "this", "onConsecutiveCalls": "this", "returnArgument": "this", "returnCallback": "this", "returnSelf": "this", "returnValue": "this", "returnValueMap": "this"}, "target": "11.0"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        self::assertTrue(is_array($a));
        self::assertTrue(is_float($a));
        self::assertTrue(is_nan($a));
        self::assertTrue(is_infinite($a));
        self::assertTrue(is_null($a));
        self::assertTrue(empty($a));
        self::assertFalse(empty($a));
        self::assertTrue(is_dir($a));
        self::assertFalse(is_readable($a));
        self::assertTrue(file_exists($a));
        self::assertTrue(array_key_exists('a', $a));
        self::assertTrue(str_contains($a, 'b'));
        self::assertTrue(str_starts_with($a, 'b'));
        self::assertFalse(!str_ends_with($a, 'b'));
        self::assertTrue($a instanceof B);
        self::assertSame(1, count($a));
        self::assertInternalType('array', $a);
        self::assertNotInternalType("null", $a);
        self::assertSame(1, 2);
        self::assertTrue(false);
        $this->once(); $this->once(); $this->any();
        $this->returnValue(1); $this->onConsecutiveCalls(1); $this->returnSelf();
        self::createStub(A::class); self::fail();
    }
    static function helper() { $this->once(); self::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_test_case_static_method_calls_5() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"#,
        r#"{"call_type": "static", "methods": {"any": "this", "atLeast": "this", "atLeastOnce": "this", "atMost": "this", "exactly": "this", "never": "this", "once": "this", "throwException": "this"}, "target": "newest"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        static::assertTrue(is_array($a));
        static::assertTrue(is_float($a));
        static::assertTrue(is_nan($a));
        static::assertTrue(is_infinite($a));
        static::assertTrue(is_null($a));
        static::assertTrue(empty($a));
        static::assertFalse(empty($a));
        static::assertTrue(is_dir($a));
        static::assertFalse(is_readable($a));
        static::assertTrue(file_exists($a));
        static::assertTrue(array_key_exists('a', $a));
        static::assertTrue(str_contains($a, 'b'));
        static::assertTrue(str_starts_with($a, 'b'));
        static::assertFalse(!str_ends_with($a, 'b'));
        static::assertTrue($a instanceof B);
        static::assertSame(1, count($a));
        static::assertInternalType('array', $a);
        static::assertNotInternalType("null", $a);
        static::assertSame(1, 2);
        static::assertTrue(false);
        $this->once(); $this->once(); $this->any();
        static::returnValue(1); static::onConsecutiveCalls(1); static::returnSelf();
        static::createStub(A::class); static::fail();
    }
    static function helper() { $this->once(); static::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn php_unit_test_case_static_method_calls_6() {
    assert_same(
        r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"#,
        r#"{"methods": {"assertTrue": "self", "any": "this", "atLeast": "this", "atLeastOnce": "this", "atMost": "this", "exactly": "this", "never": "this", "once": "this", "throwException": "this", "onConsecutiveCalls": "this", "returnArgument": "this", "returnCallback": "this", "returnSelf": "this", "returnValue": "this", "returnValueMap": "this"}, "target": "11.0"}"#,
        CODE_15,
        r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase
{
    /**
     * @expectedException FooException
     * @expectedExceptionMessageRegExp /foo.*$/
     * @expectedExceptionCode 123
     */
    function testAaa() { aaa(); }

    /** @expectedException \Ns\Bar */
    function testB() { b(); }

    /**
     * @expectedException Bar
     * @expectedExceptionMessage hey
     */
    function testC() { b(); }

    public function testFoo()
    {
        $this->setExpectedException('RuntimeException', 'Msg', 123);
        $this->setExpectedException(Foo::class);
        $this->setExpectedExceptionRegExp('RuntimeException', '/Msg.*/', 123);
        $this->expectExceptionMessageRegExp('/Msg/');
        self::assertTrue(is_array($a));
        self::assertTrue(is_float($a));
        self::assertTrue(is_nan($a));
        self::assertTrue(is_infinite($a));
        self::assertTrue(is_null($a));
        self::assertTrue(empty($a));
        static::assertFalse(empty($a));
        self::assertTrue(is_dir($a));
        static::assertFalse(is_readable($a));
        self::assertTrue(file_exists($a));
        self::assertTrue(array_key_exists('a', $a));
        self::assertTrue(str_contains($a, 'b'));
        self::assertTrue(str_starts_with($a, 'b'));
        static::assertFalse(!str_ends_with($a, 'b'));
        self::assertTrue($a instanceof B);
        static::assertSame(1, count($a));
        static::assertInternalType('array', $a);
        static::assertNotInternalType("null", $a);
        static::assertSame(1, 2);
        self::assertTrue(false);
        $this->once(); $this->once(); $this->any();
        $this->returnValue(1); $this->onConsecutiveCalls(1); $this->returnSelf();
        static::createStub(A::class); static::fail();
    }
    static function helper() { $this->once(); self::assertTrue(true); }
}
"#,
        &[],
    );
}

#[test]
fn header_comment_1() {
    assert_same(
        r#"PhpCsFixer\Fixer\Comment\HeaderCommentFixer"#,
        r#"{"comment_type": "comment", "location": "after_declare_strict", "separate": "both", "validator": "/^Copyright \\d+ Foo$/", "header": "Copyright 2024 Foo"}"#,
        CODE_16,
        CODE_16,
        &[],
    );
}

#[test]
fn header_comment_2() {
    assert_same(
        r#"PhpCsFixer\Fixer\Comment\HeaderCommentFixer"#,
        r#"{"comment_type": "comment", "location": "after_declare_strict", "separate": "both", "validator": "/^Copyright \\d+ Foo$/", "header": "Copyright 2024 Foo"}"#,
        CODE_17,
        r#"<?php

declare(strict_types=1);

/*
 * Copyright 2024 Foo
 */

/**
 * copyright 2020 Foo
 *
 * x
 */
class A {}
"#,
        &[],
    );
}

#[test]
fn header_comment_3() {
    assert_same(
        r#"PhpCsFixer\Fixer\Comment\HeaderCommentFixer"#,
        r#"{"comment_type": "PHPDoc", "location": "after_declare_strict", "separate": "both", "validator": "/^Copyright \\d+ Foo$/", "header": "Copyright 2024 Foo"}"#,
        CODE_16,
        CODE_16,
        &[],
    );
}

#[test]
fn header_comment_4() {
    assert_same(
        r#"PhpCsFixer\Fixer\Comment\HeaderCommentFixer"#,
        r#"{"comment_type": "PHPDoc", "location": "after_declare_strict", "separate": "both", "validator": "/^Copyright \\d+ Foo$/", "header": "Copyright 2024 Foo"}"#,
        CODE_17,
        r#"<?php

declare(strict_types=1);

/**
 * Copyright 2024 Foo
 */

/**
 * copyright 2020 Foo
 *
 * x
 */
class A {}
"#,
        &[],
    );
}

#[test]
fn header_comment_5() {
    assert_same(
        r#"PhpCsFixer\Fixer\Comment\HeaderCommentFixer"#,
        r##"{"comment_type": "comment", "location": "after_declare_strict", "separate": "both", "validator": "#copyright \\d+#i", "header": "Copyright 2024 Foo"}"##,
        CODE_16,
        CODE_16,
        &[],
    );
}

#[test]
fn header_comment_6() {
    assert_same(
        r#"PhpCsFixer\Fixer\Comment\HeaderCommentFixer"#,
        r##"{"comment_type": "comment", "location": "after_declare_strict", "separate": "both", "validator": "#copyright \\d+#i", "header": "Copyright 2024 Foo"}"##,
        CODE_17,
        r#"<?php

declare(strict_types=1);

/**
 * copyright 2020 Foo
 *
 * x
 */

class A {}
"#,
        &[],
    );
}

#[test]
fn header_comment_7() {
    assert_same(
        r#"PhpCsFixer\Fixer\Comment\HeaderCommentFixer"#,
        r##"{"comment_type": "PHPDoc", "location": "after_declare_strict", "separate": "both", "validator": "#copyright \\d+#i", "header": "Copyright 2024 Foo"}"##,
        CODE_16,
        CODE_16,
        &[],
    );
}

#[test]
fn header_comment_8() {
    assert_same(
        r#"PhpCsFixer\Fixer\Comment\HeaderCommentFixer"#,
        r##"{"comment_type": "PHPDoc", "location": "after_declare_strict", "separate": "both", "validator": "#copyright \\d+#i", "header": "Copyright 2024 Foo"}"##,
        CODE_17,
        r#"<?php

declare(strict_types=1);

/**
 * copyright 2020 Foo
 *
 * x
 */

class A {}
"#,
        &[],
    );
}
