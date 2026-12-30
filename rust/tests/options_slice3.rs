//! Rule options; the expected code comes from blink.

use ecs_rust::ecs_config::read;
use ecs_rust::stream::Stream;

fn fix(class: &str, config: &str, code: &str) -> String {
    let json = format!(
        r#"{{"rules": [{{"class": {}, "config": {config}}}]}}"#,
        json_string(class)
    );
    let config = read(&json).unwrap();
    assert!(config.config_ignored.is_empty());
    let mut s = Stream::from_source(code.as_bytes());
    for fixer in &config.fixers {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    String::from_utf8(s.render()).unwrap()
}

fn json_string(v: &str) -> String {
    format!("\"{}\"", v.replace('\\', "\\\\"))
}

const PHP_UNIT_SIZE_CLASS_GROUP_MEDIUM_INPUT: &str = r#"<?php
class FooTest extends TestCase {}

/**
 * Foo
 */
final class BarTest extends TestCase {}

/** @medium */
class BazTest extends TestCase {}

abstract class AbsTest extends TestCase {}
"#;

#[test]
fn php_unit_size_class_group_medium() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitSizeClassFixer"#,
            r#"{"group": "medium"}"#,
            PHP_UNIT_SIZE_CLASS_GROUP_MEDIUM_INPUT,
        ),
        r#"<?php

/**
 * @medium
 */
class FooTest extends TestCase {}

/**
 * Foo
 * @medium
 */
final class BarTest extends TestCase {}

/** @medium */
class BazTest extends TestCase {}

abstract class AbsTest extends TestCase {}
"#
    );
}

#[test]
fn php_unit_size_class_group_large() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitSizeClassFixer"#,
            r#"{"group": "large"}"#,
            PHP_UNIT_SIZE_CLASS_GROUP_MEDIUM_INPUT,
        ),
        r#"<?php

/**
 * @large
 */
class FooTest extends TestCase {}

/**
 * Foo
 * @large
 */
final class BarTest extends TestCase {}

/** @medium */
class BazTest extends TestCase {}

abstract class AbsTest extends TestCase {}
"#
    );
}

#[test]
fn php_unit_size_class_group_unknown() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitSizeClassFixer"#,
            r#"{"group": "huge"}"#,
            PHP_UNIT_SIZE_CLASS_GROUP_MEDIUM_INPUT,
        ),
        r#"<?php

/**
 * @huge
 */
class FooTest extends TestCase {}

/**
 * Foo
 * @huge
 */
final class BarTest extends TestCase {}

/** @medium */
class BazTest extends TestCase {}

abstract class AbsTest extends TestCase {}
"#
    );
}

#[test]
fn php_unit_size_class_group_empty() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitSizeClassFixer"#,
            r#"{"group": ""}"#,
            PHP_UNIT_SIZE_CLASS_GROUP_MEDIUM_INPUT,
        ),
        r#"<?php

/**
 * @small
 */
class FooTest extends TestCase {}

/**
 * Foo
 * @small
 */
final class BarTest extends TestCase {}

/** @medium */
class BazTest extends TestCase {}

abstract class AbsTest extends TestCase {}
"#
    );
}

#[test]
fn php_unit_size_class_group_not_a_string() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitSizeClassFixer"#,
            r#"{"group": 5}"#,
            PHP_UNIT_SIZE_CLASS_GROUP_MEDIUM_INPUT,
        ),
        r#"<?php

/**
 * @small
 */
class FooTest extends TestCase {}

/**
 * Foo
 * @small
 */
final class BarTest extends TestCase {}

/** @medium */
class BazTest extends TestCase {}

abstract class AbsTest extends TestCase {}
"#
    );
}

const PHP_UNIT_STRICT_ASSERTIONS_ONE_INPUT: &str = r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        $this->assertEquals(1, $a);
        self::assertNotEquals(1, $a, 'msg');
        static::assertAttributeEquals(1, 'a', $b);
        $this->assertAttributeNotEquals(1, 'a', $b);
        $this->assertEquals(1, $a, 'm', 0.1);
        $this->assertEquals(1);
        $other->assertEquals(1, 2);
    }
}
$this->assertEquals(1, 2);
$this->assertNotEquals(1, 2);
"#;

#[test]
fn php_unit_strict_assertions_one() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitStrictFixer"#,
            r#"{"assertions": ["assertEquals"]}"#,
            PHP_UNIT_STRICT_ASSERTIONS_ONE_INPUT,
        ),
        r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        $this->assertSame(1, $a);
        self::assertNotEquals(1, $a, 'msg');
        static::assertAttributeEquals(1, 'a', $b);
        $this->assertAttributeNotEquals(1, 'a', $b);
        $this->assertEquals(1, $a, 'm', 0.1);
        $this->assertEquals(1);
        $other->assertEquals(1, 2);
    }
}
$this->assertSame(1, 2);
$this->assertNotEquals(1, 2);
"#
    );
}

#[test]
fn php_unit_strict_assertions_two() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitStrictFixer"#,
            r#"{"assertions": ["assertNotEquals", "assertAttributeEquals"]}"#,
            PHP_UNIT_STRICT_ASSERTIONS_ONE_INPUT,
        ),
        r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        $this->assertEquals(1, $a);
        self::assertNotSame(1, $a, 'msg');
        static::assertAttributeSame(1, 'a', $b);
        $this->assertAttributeNotEquals(1, 'a', $b);
        $this->assertEquals(1, $a, 'm', 0.1);
        $this->assertEquals(1);
        $other->assertEquals(1, 2);
    }
}
$this->assertEquals(1, 2);
$this->assertNotSame(1, 2);
"#
    );
}

#[test]
fn php_unit_strict_assertions_empty() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitStrictFixer"#,
            r#"{"assertions": []}"#,
            PHP_UNIT_STRICT_ASSERTIONS_ONE_INPUT,
        ),
        PHP_UNIT_STRICT_ASSERTIONS_ONE_INPUT
    );
}

#[test]
fn php_unit_strict_assertions_unknown() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitStrictFixer"#,
            r#"{"assertions": ["assertFoo", "assertequals", "assertAttributeNotEquals"]}"#,
            PHP_UNIT_STRICT_ASSERTIONS_ONE_INPUT,
        ),
        r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        $this->assertEquals(1, $a);
        self::assertNotEquals(1, $a, 'msg');
        static::assertAttributeEquals(1, 'a', $b);
        $this->assertAttributeNotSame(1, 'a', $b);
        $this->assertEquals(1, $a, 'm', 0.1);
        $this->assertEquals(1);
        $other->assertEquals(1, 2);
    }
}
$this->assertEquals(1, 2);
$this->assertNotEquals(1, 2);
"#
    );
}

#[test]
fn php_unit_strict_assertions_not_strings() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitStrictFixer"#,
            r#"{"assertions": ["assertEquals", 1]}"#,
            PHP_UNIT_STRICT_ASSERTIONS_ONE_INPUT,
        ),
        r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        $this->assertSame(1, $a);
        self::assertNotSame(1, $a, 'msg');
        static::assertAttributeSame(1, 'a', $b);
        $this->assertAttributeNotSame(1, 'a', $b);
        $this->assertEquals(1, $a, 'm', 0.1);
        $this->assertEquals(1);
        $other->assertEquals(1, 2);
    }
}
$this->assertSame(1, 2);
$this->assertNotSame(1, 2);
"#
    );
}

#[test]
fn php_unit_strict_assertions_not_a_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitStrictFixer"#,
            r#"{"assertions": "assertEquals"}"#,
            PHP_UNIT_STRICT_ASSERTIONS_ONE_INPUT,
        ),
        r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        $this->assertSame(1, $a);
        self::assertNotSame(1, $a, 'msg');
        static::assertAttributeSame(1, 'a', $b);
        $this->assertAttributeNotSame(1, 'a', $b);
        $this->assertEquals(1, $a, 'm', 0.1);
        $this->assertEquals(1);
        $other->assertEquals(1, 2);
    }
}
$this->assertSame(1, 2);
$this->assertNotSame(1, 2);
"#
    );
}

#[test]
fn php_unit_test_annotation_style_annotation() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestAnnotationFixer"#,
            r#"{"style": "annotation"}"#,
            r#"<?php
class FooTest extends TestCase
{
    public function testFoo() {}

    /**
     * Doc.
     */
    public function testBar() {}

    /** @test */
    public function baz() {}

    /**
     * @test
     */
    public function testQux() {}

    /** single */
    public function test_snake_case() {}

    /**
     * @depends testFoo
     * @depends test_snake_case
     * @depends   baz
     * @Depends testBar
     * @depends testfoo
     */
    public function testWithDepends() {}

    public function helper() {}

    function test() {}

    function testing() {}

    function test_() {}

    function test1() {}

    #[Attr]
    // c
    final public function testAttr() {}

    public static function testStatic() {}

    /**
     * @testWith [1]
     * @testdox foo
     */
    public function testWithData($a) {}

    /** @dataProvider p */
    public function testOneLineTag($a) {}

    /**
     * text @test
     */
    public function testInline() { $f = function () {}; $g = function &() {}; }

    abstract public function testAbs();
}
class Other { public function testX() {} }
"#,
        ),
        r#"<?php
class FooTest extends TestCase
{
    /**
     * @test
     */
    public function foo() {}

    /**
     * Doc.
     *
     * @test
     */
    public function bar() {}

    /** @test */
    public function baz() {}

    /**
     * @test
     */
    public function testQux() {}

    /**
     * single
     *
     * @test
     */
    public function snake_case() {}

    /**
     * @depends foo
     * @depends snake_case
     * @depends   baz
     * @Depends testBar
     * @depends testfoo
     *
     * @test
     */
    public function withDepends() {}

    public function helper() {}

    /**
     * @test
     */
    function test() {}

    /**
     * @test
     */
    function testing() {}

    /**
     * @test
     */
    function test_() {}

    /**
     * @test
     */
    function test1() {}

    /**
     * @test
     */
    #[Attr]
    // c
    final public function attr() {}

    public static /**
     * @test
     */
    function static() {}

    /**
     * @testWith [1]
     * @testdox foo
     *
     * @test
     */
    public function withData($a) {}

    /**
     * @dataProvider p
     *
     * @test
     */
    public function oneLineTag($a) {}

    /**
     * text @test
     *
     * @test
     */
    public function inline() { $f = function () {}; $g = function &() {}; }

    /**
     * @test
     */
    abstract public function abs();
}
class Other { public function testX() {} }
"#
    );
}

const PHP_UNIT_TEST_ANNOTATION_STYLE_PREFIX_INPUT: &str = r#"<?php
class ATest extends TestCase {
    /** @test */
    public function foo() {}
    /**
     * @test
     * @depends foo
     * @depends testBar
     */
    public function bar() {}
}
"#;

#[test]
fn php_unit_test_annotation_style_prefix() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestAnnotationFixer"#,
            r#"{"style": "prefix"}"#,
            PHP_UNIT_TEST_ANNOTATION_STYLE_PREFIX_INPUT,
        ),
        r#"<?php
class ATest extends TestCase {
    /** */
    public function testFoo() {}
    /**
     *
     * @depends testFoo
     * @depends testBar
     */
    public function testBar() {}
}
"#
    );
}

#[test]
fn php_unit_test_annotation_style_not_a_string() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestAnnotationFixer"#,
            r#"{"style": 1}"#,
            PHP_UNIT_TEST_ANNOTATION_STYLE_PREFIX_INPUT,
        ),
        r#"<?php
class ATest extends TestCase {
    /** */
    public function testFoo() {}
    /**
     *
     * @depends testFoo
     * @depends testBar
     */
    public function testBar() {}
}
"#
    );
}

#[test]
fn php_unit_test_annotation_style_annotation_indents() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestAnnotationFixer"#,
            r#"{"style": "annotation"}"#,
            r#"<?php
class ATest extends TestCase {
	function testA() {}

	/**
	 * a
	 */
	function testB() {} function testC() {}

    // comment
    function testD() {}
    /* c */ function testE() {}
}
"#,
        ),
        r#"<?php
class ATest extends TestCase {
	/**
	 * @test
	 */
	function a() {}

	/**
	 * a
	 *
	 * @test
	 */
	function b() {} /**
	 * @test
	 */
	function c() {}

    // comment
    /**
     * @test
     */
    function d() {}
    /* c */ /**
     * @test
     */
    function e() {}
}
"#
    );
}

#[test]
fn php_unit_test_annotation_style_annotation_one_line() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestAnnotationFixer"#,
            r#"{"style": "annotation"}"#,
            r#"<?php class ATest extends TestCase { function testA() {} }
"#,
        ),
        r#"<?php class ATest extends TestCase { /**
 * @test
 */
function a() {} }
"#
    );
}

#[test]
fn php_unit_test_annotation_style_annotation_already() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestAnnotationFixer"#,
            r#"{"style": "annotation"}"#,
            PHP_UNIT_TEST_ANNOTATION_STYLE_PREFIX_INPUT,
        ),
        r#"<?php
class ATest extends TestCase {
    /** @test */
    public function foo() {}
    /**
     * @test
     * @depends foo
     * @depends bar
     */
    public function bar() {}
}
"#
    );
}

const PHP_UNIT_TEST_CASE_STATIC_METHOD_CALLS_THIS_INPUT: &str = r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        $this->assertSame(1, 2);
        self::assertSame(1, 2);
        static::assertSame(1, 2);
        $THIS->assertTrue(true);
        SELF::assertTrue(true);
        STATIC::assertTrue(true);
        $this->markTestSkipped();
        $this->foo();
        $other->assertSame(1, 2);
        $f = function () { $this->assertSame(1, 2); self::assertSame(1, 2); };
        $g = static fn () => self::assertNull(null);
        $h = $this->assertSame(...);
        $i = self::assertSame(...);
        $o = new class extends TestCase { function a() { $this->assertSame(1, 2); static::assertSame(1, 2); } };
        $this -> assertSame /* c */ (1, 2);
        self :: assertNull(null);
    }

    public static function helper()
    {
        self::assertSame(1, 2);
        static::assertSame(1, 2);
    }

    #[Foo]
    // comment
    final public static function helper2(): void
    {
        static::assertFalse(false);
    }

    /** doc */
    static function helper3(): void
    {
        self::assertFalse(false);
    }

    abstract static protected function helper4();

    public function testB() { static::assertFalse(false); self::assertCount(1, []); $this->assertCount(1, []); }
}
class Other { function a() { $this->assertSame(1, 2); } }
"#;

#[test]
fn php_unit_test_case_static_method_calls_this() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"#,
            r#"{"call_type": "this"}"#,
            PHP_UNIT_TEST_CASE_STATIC_METHOD_CALLS_THIS_INPUT,
        ),
        r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        $this->assertSame(1, 2);
        $this->assertSame(1, 2);
        $this->assertSame(1, 2);
        $THIS->assertTrue(true);
        $this->assertTrue(true);
        $this->assertTrue(true);
        $this->markTestSkipped();
        $this->foo();
        $other->assertSame(1, 2);
        $f = function () { $this->assertSame(1, 2); self::assertSame(1, 2); };
        $g = static fn () => $this->assertNull(null);
        $h = $this->assertSame(...);
        $i = self::assertSame(...);
        $o = new class extends TestCase { function a() { $this->assertSame(1, 2); $this->assertSame(1, 2); } };
        $this -> assertSame /* c */ (1, 2);
        $this -> assertNull(null);
    }

    public static function helper()
    {
        self::assertSame(1, 2);
        static::assertSame(1, 2);
    }

    #[Foo]
    // comment
    final public static function helper2(): void
    {
        static::assertFalse(false);
    }

    /** doc */
    static function helper3(): void
    {
        self::assertFalse(false);
    }

    abstract static protected function helper4();

    public function testB() { $this->assertFalse(false); $this->assertCount(1, []); $this->assertCount(1, []); }
}
class Other { function a() { $this->assertSame(1, 2); } }
"#
    );
}

#[test]
fn php_unit_test_case_static_method_calls_self() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"#,
            r#"{"call_type": "self"}"#,
            PHP_UNIT_TEST_CASE_STATIC_METHOD_CALLS_THIS_INPUT,
        ),
        r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        self::assertSame(1, 2);
        self::assertSame(1, 2);
        self::assertSame(1, 2);
        self::assertTrue(true);
        SELF::assertTrue(true);
        self::assertTrue(true);
        self::markTestSkipped();
        $this->foo();
        $other->assertSame(1, 2);
        $f = function () { $this->assertSame(1, 2); self::assertSame(1, 2); };
        $g = static fn () => self::assertNull(null);
        $h = $this->assertSame(...);
        $i = self::assertSame(...);
        $o = new class extends TestCase { function a() { self::assertSame(1, 2); self::assertSame(1, 2); } };
        self :: assertSame /* c */ (1, 2);
        self :: assertNull(null);
    }

    public static function helper()
    {
        self::assertSame(1, 2);
        self::assertSame(1, 2);
    }

    #[Foo]
    // comment
    final public static function helper2(): void
    {
        self::assertFalse(false);
    }

    /** doc */
    static function helper3(): void
    {
        self::assertFalse(false);
    }

    abstract static protected function helper4();

    public function testB() { self::assertFalse(false); self::assertCount(1, []); self::assertCount(1, []); }
}
class Other { function a() { $this->assertSame(1, 2); } }
"#
    );
}

#[test]
fn php_unit_test_case_static_method_calls_static() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"#,
            r#"{"call_type": "static"}"#,
            PHP_UNIT_TEST_CASE_STATIC_METHOD_CALLS_THIS_INPUT,
        ),
        r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        static::assertSame(1, 2);
        static::assertSame(1, 2);
        static::assertSame(1, 2);
        static::assertTrue(true);
        static::assertTrue(true);
        STATIC::assertTrue(true);
        static::markTestSkipped();
        $this->foo();
        $other->assertSame(1, 2);
        $f = function () { $this->assertSame(1, 2); self::assertSame(1, 2); };
        $g = static fn () => static::assertNull(null);
        $h = $this->assertSame(...);
        $i = self::assertSame(...);
        $o = new class extends TestCase { function a() { static::assertSame(1, 2); static::assertSame(1, 2); } };
        static :: assertSame /* c */ (1, 2);
        static :: assertNull(null);
    }

    public static function helper()
    {
        static::assertSame(1, 2);
        static::assertSame(1, 2);
    }

    #[Foo]
    // comment
    final public static function helper2(): void
    {
        static::assertFalse(false);
    }

    /** doc */
    static function helper3(): void
    {
        static::assertFalse(false);
    }

    abstract static protected function helper4();

    public function testB() { static::assertFalse(false); static::assertCount(1, []); static::assertCount(1, []); }
}
class Other { function a() { $this->assertSame(1, 2); } }
"#
    );
}

#[test]
fn php_unit_test_case_static_method_calls_unknown() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"#,
            r#"{"call_type": "parent"}"#,
            PHP_UNIT_TEST_CASE_STATIC_METHOD_CALLS_THIS_INPUT,
        ),
        r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        static::assertSame(1, 2);
        static::assertSame(1, 2);
        static::assertSame(1, 2);
        static::assertTrue(true);
        static::assertTrue(true);
        STATIC::assertTrue(true);
        static::markTestSkipped();
        $this->foo();
        $other->assertSame(1, 2);
        $f = function () { $this->assertSame(1, 2); self::assertSame(1, 2); };
        $g = static fn () => static::assertNull(null);
        $h = $this->assertSame(...);
        $i = self::assertSame(...);
        $o = new class extends TestCase { function a() { static::assertSame(1, 2); static::assertSame(1, 2); } };
        static :: assertSame /* c */ (1, 2);
        static :: assertNull(null);
    }

    public static function helper()
    {
        static::assertSame(1, 2);
        static::assertSame(1, 2);
    }

    #[Foo]
    // comment
    final public static function helper2(): void
    {
        static::assertFalse(false);
    }

    /** doc */
    static function helper3(): void
    {
        static::assertFalse(false);
    }

    abstract static protected function helper4();

    public function testB() { static::assertFalse(false); static::assertCount(1, []); static::assertCount(1, []); }
}
class Other { function a() { $this->assertSame(1, 2); } }
"#
    );
}

#[test]
fn php_unit_test_case_static_method_calls_not_a_string() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestCaseStaticMethodCallsFixer"#,
            r#"{"call_type": true}"#,
            PHP_UNIT_TEST_CASE_STATIC_METHOD_CALLS_THIS_INPUT,
        ),
        r#"<?php
class FooTest extends TestCase
{
    public function testA()
    {
        static::assertSame(1, 2);
        static::assertSame(1, 2);
        static::assertSame(1, 2);
        static::assertTrue(true);
        static::assertTrue(true);
        STATIC::assertTrue(true);
        static::markTestSkipped();
        $this->foo();
        $other->assertSame(1, 2);
        $f = function () { $this->assertSame(1, 2); self::assertSame(1, 2); };
        $g = static fn () => static::assertNull(null);
        $h = $this->assertSame(...);
        $i = self::assertSame(...);
        $o = new class extends TestCase { function a() { static::assertSame(1, 2); static::assertSame(1, 2); } };
        static :: assertSame /* c */ (1, 2);
        static :: assertNull(null);
    }

    public static function helper()
    {
        static::assertSame(1, 2);
        static::assertSame(1, 2);
    }

    #[Foo]
    // comment
    final public static function helper2(): void
    {
        static::assertFalse(false);
    }

    /** doc */
    static function helper3(): void
    {
        static::assertFalse(false);
    }

    abstract static protected function helper4();

    public function testB() { static::assertFalse(false); static::assertCount(1, []); static::assertCount(1, []); }
}
class Other { function a() { $this->assertSame(1, 2); } }
"#
    );
}

const ALIGN_MULTILINE_COMMENT_PHPDOCS_ONLY_INPUT: &str = "<?php
    /**
* doc
        * b

  text
   */
    /*
* like
      *
   */
    /*
  plain

      * star
*/
$a = 1; /*
 * inline
   */
	/*
		* tab\r
*\r
		*/
    /* single */
    /** single */
";

#[test]
fn align_multiline_comment_phpdocs_only() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\AlignMultilineCommentFixer"#,
            r#"{"comment_type": "phpdocs_only"}"#,
            ALIGN_MULTILINE_COMMENT_PHPDOCS_ONLY_INPUT,
        ),
        "<?php
    /**
     * doc
     * b
     *
     * text
     */
    /*
* like
      *
   */
    /*
  plain

      * star
*/
$a = 1; /*
 * inline
   */
	/*
		* tab\r
*\r
		*/
    /* single */
    /** single */
"
    );
}

#[test]
fn align_multiline_comment_phpdocs_like() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\AlignMultilineCommentFixer"#,
            r#"{"comment_type": "phpdocs_like"}"#,
            ALIGN_MULTILINE_COMMENT_PHPDOCS_ONLY_INPUT,
        ),
        "<?php
    /**
     * doc
     * b
     *
     * text
     */
    /*
     * like
     *
     */
    /*
  plain

      * star
*/
$a = 1; /*
 * inline
   */
	/*
	 * tab\r
	 *\r
	 */
    /* single */
    /** single */
"
    );
}

#[test]
fn align_multiline_comment_all_multiline() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\AlignMultilineCommentFixer"#,
            r#"{"comment_type": "all_multiline"}"#,
            ALIGN_MULTILINE_COMMENT_PHPDOCS_ONLY_INPUT,
        ),
        "<?php
    /**
     * doc
     * b
     *
     * text
     */
    /*
     * like
     *
     */
    /*
     * plain
     *
     * star
     */
$a = 1; /*
 * inline
   */
	/*
	 * tab\r
	 *\r
	 */
    /* single */
    /** single */
"
    );
}

#[test]
fn align_multiline_comment_unknown() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\AlignMultilineCommentFixer"#,
            r#"{"comment_type": "all"}"#,
            ALIGN_MULTILINE_COMMENT_PHPDOCS_ONLY_INPUT,
        ),
        "<?php
    /**
     * doc
     * b
     *
     * text
     */
    /*
* like
      *
   */
    /*
  plain

      * star
*/
$a = 1; /*
 * inline
   */
	/*
		* tab\r
*\r
		*/
    /* single */
    /** single */
"
    );
}

#[test]
fn align_multiline_comment_not_a_string() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\AlignMultilineCommentFixer"#,
            r#"{"comment_type": 1}"#,
            ALIGN_MULTILINE_COMMENT_PHPDOCS_ONLY_INPUT,
        ),
        "<?php
    /**
     * doc
     * b
     *
     * text
     */
    /*
* like
      *
   */
    /*
  plain

      * star
*/
$a = 1; /*
 * inline
   */
	/*
		* tab\r
*\r
		*/
    /* single */
    /** single */
"
    );
}

const PHPDOC_ADD_MISSING_PARAM_ANNOTATION_TYPED_TOO_INPUT: &str = "<?php
/**
 * Foo.
 */
function a($a, int $b, ?Foo $c = null, \\Foo\\Bar|null $d = NULL, array $e = [1, [2]], string ...$f) {}

/**
 * @param int $b
 *
 * @return void
 */
function b($a, int $b, Foo $c = null, &$d, int &$e, ...$g) {}

class A
{
    /**
     * Ctor
     */
    public function __construct(private readonly int $a, #[Attr(1, 2)] protected ?string $b = 'x', public $c = self::X, callable $d = null, $e = array(1, 2), int /* c */ $f = 1 + 2) {}

    /**
     * {@inheritdoc}
     */
    public function i(int $a) {}

    /** one line */
    public function o(int $a) {}

    /**
     * @param $a
     * @param string $z
     */
    abstract protected static function p(int $a, A&B $b, (A&B)|null $c, self $d, $e = [fn () => 1], int $z = 0);

    /**
     * none
     */
    public function q() {}
}

/**
 * closure
 */
$x = function (int $a) {};

/**\r
 * crlf\r
 */\r
function r(int $a, $b) {}
";

#[test]
fn phpdoc_add_missing_param_annotation_typed_too() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocAddMissingParamAnnotationFixer"#,
            r#"{"only_untyped": false}"#,
            PHPDOC_ADD_MISSING_PARAM_ANNOTATION_TYPED_TOO_INPUT,
        ),
        "<?php
/**
 * Foo.
 * @param mixed $a
 * @param int $b
 * @param ?Foo $c
 * @param null|\\Foo\\Bar|null $d
 * @param array $e
 * @param string[] $f
 */
function a($a, int $b, ?Foo $c = null, \\Foo\\Bar|null $d = NULL, array $e = [1, [2]], string ...$f) {}

/**
 * @param int $b
 * @param mixed $a
 * @param null|Foo $c
 * @param mixed $d
 * @param int $e
 * @param array $g
 *
 * @return void
 */
function b($a, int $b, Foo $c = null, &$d, int &$e, ...$g) {}

class A
{
    /**
     * Ctor
     * @param int $a
     * @param ?string $b
     * @param mixed $c
     * @param null|callable $d
     * @param mixed $e
     * @param int $f
     */
    public function __construct(private readonly int $a, #[Attr(1, 2)] protected ?string $b = 'x', public $c = self::X, callable $d = null, $e = array(1, 2), int /* c */ $f = 1 + 2) {}

    /**
     * {@inheritdoc}
     */
    public function i(int $a) {}

    /** one line */
    public function o(int $a) {}

    /**
     * @param $a
     * @param string $z
     * @param AB $b
     * @param (AB)|null $c
     * @param self $d
     * @param mixed $e
     */
    abstract protected static function p(int $a, A&B $b, (A&B)|null $c, self $d, $e = [fn () => 1], int $z = 0);

    /**
     * none
     */
    public function q() {}
}

/**
 * closure
 */
$x = function (int $a) {};

/**\r
 * crlf\r
 * @param int $a\r
 * @param mixed $b\r
 */\r
function r(int $a, $b) {}
"
    );
}

#[test]
fn phpdoc_add_missing_param_annotation_only_untyped() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocAddMissingParamAnnotationFixer"#,
            r#"{"only_untyped": true}"#,
            PHPDOC_ADD_MISSING_PARAM_ANNOTATION_TYPED_TOO_INPUT,
        ),
        "<?php
/**
 * Foo.
 * @param mixed $a
 */
function a($a, int $b, ?Foo $c = null, \\Foo\\Bar|null $d = NULL, array $e = [1, [2]], string ...$f) {}

/**
 * @param int $b
 * @param mixed $a
 * @param mixed $d
 *
 * @return void
 */
function b($a, int $b, Foo $c = null, &$d, int &$e, ...$g) {}

class A
{
    /**
     * Ctor
     * @param mixed $c
     * @param mixed $e
     */
    public function __construct(private readonly int $a, #[Attr(1, 2)] protected ?string $b = 'x', public $c = self::X, callable $d = null, $e = array(1, 2), int /* c */ $f = 1 + 2) {}

    /**
     * {@inheritdoc}
     */
    public function i(int $a) {}

    /** one line */
    public function o(int $a) {}

    /**
     * @param $a
     * @param string $z
     * @param mixed $e
     */
    abstract protected static function p(int $a, A&B $b, (A&B)|null $c, self $d, $e = [fn () => 1], int $z = 0);

    /**
     * none
     */
    public function q() {}
}

/**
 * closure
 */
$x = function (int $a) {};

/**\r
 * crlf\r
 * @param mixed $b\r
 */\r
function r(int $a, $b) {}
"
    );
}

#[test]
fn phpdoc_add_missing_param_annotation_not_a_bool() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocAddMissingParamAnnotationFixer"#,
            r#"{"only_untyped": "no"}"#,
            PHPDOC_ADD_MISSING_PARAM_ANNOTATION_TYPED_TOO_INPUT,
        ),
        "<?php
/**
 * Foo.
 * @param mixed $a
 */
function a($a, int $b, ?Foo $c = null, \\Foo\\Bar|null $d = NULL, array $e = [1, [2]], string ...$f) {}

/**
 * @param int $b
 * @param mixed $a
 * @param mixed $d
 *
 * @return void
 */
function b($a, int $b, Foo $c = null, &$d, int &$e, ...$g) {}

class A
{
    /**
     * Ctor
     * @param mixed $c
     * @param mixed $e
     */
    public function __construct(private readonly int $a, #[Attr(1, 2)] protected ?string $b = 'x', public $c = self::X, callable $d = null, $e = array(1, 2), int /* c */ $f = 1 + 2) {}

    /**
     * {@inheritdoc}
     */
    public function i(int $a) {}

    /** one line */
    public function o(int $a) {}

    /**
     * @param $a
     * @param string $z
     * @param mixed $e
     */
    abstract protected static function p(int $a, A&B $b, (A&B)|null $c, self $d, $e = [fn () => 1], int $z = 0);

    /**
     * none
     */
    public function q() {}
}

/**
 * closure
 */
$x = function (int $a) {};

/**\r
 * crlf\r
 * @param mixed $b\r
 */\r
function r(int $a, $b) {}
"
    );
}

const PHPDOC_INLINE_TAG_NORMALIZER_TAGS_CUSTOM_INPUT: &str = r#"<?php
/**
 * @{link  http://a} and {{ @link http://b }} and {@see  Foo } and @{see Bar}
 * {@Example  x} @{example} {@id   } {@internal a} {@inheritdoc} {@inheritdocs} {@source s} {@toc} {@tutorial t}
 * {@links x } {@foo  bar } @{foo} {@Foo-bar  baz } {@foo-bar} {@foobar  x} {@ FOO	y }
 * {@link
 * multi } {@link unclosed
 */
function a() {}
/** {@link  a } @{foo  b } */
$x = 1;
/* {@link  a } */
"#;

#[test]
fn phpdoc_inline_tag_normalizer_tags_custom() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocInlineTagNormalizerFixer"#,
            r#"{"tags": ["foo", "see"]}"#,
            PHPDOC_INLINE_TAG_NORMALIZER_TAGS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * @{link  http://a} and {{ @link http://b }} and {@see Foo} and {@see Bar}
 * {@Example  x} @{example} {@id   } {@internal a} {@inheritdoc} {@inheritdocs} {@source s} {@toc} {@tutorial t}
 * {@links x } {@foo bar} {@foo} {@Foo -bar  baz} {@foo -bar} {@foobar  x} {@FOO y}
 * {@link
 * multi } {@link unclosed
 */
function a() {}
/** {@link  a } {@foo b} */
$x = 1;
/* {@link  a } */
"#
    );
}

#[test]
fn phpdoc_inline_tag_normalizer_tags_empty() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocInlineTagNormalizerFixer"#,
            r#"{"tags": []}"#,
            PHPDOC_INLINE_TAG_NORMALIZER_TAGS_CUSTOM_INPUT,
        ),
        PHPDOC_INLINE_TAG_NORMALIZER_TAGS_CUSTOM_INPUT
    );
}

#[test]
fn phpdoc_inline_tag_normalizer_tags_prefix_first() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocInlineTagNormalizerFixer"#,
            r#"{"tags": ["link", "links", "foo-bar", "foo"]}"#,
            PHPDOC_INLINE_TAG_NORMALIZER_TAGS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * {@link http://a} and {@link http://b} and {@see  Foo } and @{see Bar}
 * {@Example  x} @{example} {@id   } {@internal a} {@inheritdoc} {@inheritdocs} {@source s} {@toc} {@tutorial t}
 * {@links x} {@foo bar} {@foo} {@Foo-bar baz} {@foo-bar} {@foobar  x} {@FOO y}
 * {@link
 * multi } {@link unclosed
 */
function a() {}
/** {@link a} {@foo b} */
$x = 1;
/* {@link  a } */
"#
    );
}

#[test]
fn phpdoc_inline_tag_normalizer_tags_mixed_case() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocInlineTagNormalizerFixer"#,
            r#"{"tags": ["FOO", "Link"]}"#,
            PHPDOC_INLINE_TAG_NORMALIZER_TAGS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * {@link http://a} and {@link http://b} and {@see  Foo } and @{see Bar}
 * {@Example  x} @{example} {@id   } {@internal a} {@inheritdoc} {@inheritdocs} {@source s} {@toc} {@tutorial t}
 * {@links x } {@foo bar} {@foo} {@Foo -bar  baz} {@foo -bar} {@foobar  x} {@FOO y}
 * {@link
 * multi } {@link unclosed
 */
function a() {}
/** {@link a} {@foo b} */
$x = 1;
/* {@link  a } */
"#
    );
}

#[test]
fn phpdoc_inline_tag_normalizer_tags_not_strings() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocInlineTagNormalizerFixer"#,
            r#"{"tags": ["toc", 1, null, "id"]}"#,
            PHPDOC_INLINE_TAG_NORMALIZER_TAGS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * @{link  http://a} and {{ @link http://b }} and {@see  Foo } and @{see Bar}
 * {@Example  x} @{example} {@id} {@internal a} {@inheritdoc} {@inheritdocs} {@source s} {@toc} {@tutorial t}
 * {@links x } {@foo  bar } @{foo} {@Foo-bar  baz } {@foo-bar} {@foobar  x} {@ FOO	y }
 * {@link
 * multi } {@link unclosed
 */
function a() {}
/** {@link  a } @{foo  b } */
$x = 1;
/* {@link  a } */
"#
    );
}

#[test]
fn phpdoc_inline_tag_normalizer_tags_not_a_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocInlineTagNormalizerFixer"#,
            r#"{"tags": "foo"}"#,
            PHPDOC_INLINE_TAG_NORMALIZER_TAGS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * {@link http://a} and {@link http://b} and {@see  Foo } and @{see Bar}
 * {@Example x} {@example} {@id} {@internal a} {@inheritdoc} {@inheritdocs} {@source s} {@toc} {@tutorial t}
 * {@links x } {@foo  bar } @{foo} {@Foo-bar  baz } {@foo-bar} {@foobar  x} {@ FOO	y }
 * {@link
 * multi } {@link unclosed
 */
function a() {}
/** {@link a} @{foo  b } */
$x = 1;
/* {@link  a } */
"#
    );
}

#[test]
fn phpdoc_inline_tag_normalizer_tags_odd() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocInlineTagNormalizerFixer"#,
            r#"{"tags": ["foo-", "", "l.nk"]}"#,
            PHPDOC_INLINE_TAG_NORMALIZER_TAGS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * {@ link  http://a} and {@ link http://b} and {@ see  Foo} and {@ see Bar}
 * {@ Example  x} {@ example} {@ id} {@ internal a} {@ inheritdoc} {@ inheritdocs} {@ source s} {@ toc} {@ tutorial t}
 * {@ links x} {@ foo  bar} {@ foo} {@Foo- bar  baz} {@foo- bar} {@ foobar  x} {@ FOO	y}
 * {@link
 * multi } {@link unclosed
 */
function a() {}
/** {@ link  a} {@ foo  b} */
$x = 1;
/* {@link  a } */
"#
    );
}

const PHPDOC_LINE_SPAN_ALL_SINGLE_INPUT: &str = "<?php
/** class */
#[Attr]
final class A
{
    /** trait */
    use T;

    /** const */
    public const A = 1;

    /** const2 */
    const B = 1;

    /** prop */
    public ?int $a;

    /** prop2 */
    var $b;

    /** prop3 */
    private static \\Foo|Bar $c;

    /** method */
    public function a()
    {
        /** other in body */
        $x = 1;
        /**
         * other multi
         */
        $y = function () {
            /** in closure */
            return 1;
        };
    }

    /**
     * multi method
     */
    #[Attr]
    abstract protected function b();

    /**
     * two
     * lines
     */
    function c() {}

    /**
     *
     * padded
     *
     */
    public $d;

    /**
     */
    public $e;

    /** */
    public $f;
}

/** function */
function f() {}

/**
 * multi function
 */
function g() {}

/** enum */
enum E
{
    /** case */
    case A;
    /**
     * multi case
     */
    case B;
}

/** other */
$x = 1;

/**
 * other multi
 */
$y = /** inline */ fn () => 1;

/** fn */
fn () => 1;

/** interface */
interface I {
    /**
     * multi const
     */
    const X = 1;
    /**
     * @return int
     */
    public function m();
}
/**\r
 * crlf\r
 */\r
trait T {}
";

#[test]
fn phpdoc_line_span_all_single() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer"#,
            r#"{"class": "single", "trait_import": "single", "const": "single", "property": "single", "method": "single", "case": "single", "function": "single", "other": "single"}"#,
            PHPDOC_LINE_SPAN_ALL_SINGLE_INPUT,
        ),
        "<?php
/** class */
#[Attr]
final class A
{
    /** trait */
    use T;

    /** const */
    public const A = 1;

    /** const2 */
    const B = 1;

    /** prop */
    public ?int $a;

    /** prop2 */
    var $b;

    /** prop3 */
    private static \\Foo|Bar $c;

    /** method */
    public function a()
    {
        /** other in body */
        $x = 1;
        /** other multi */
        $y = function () {
            /** in closure */
            return 1;
        };
    }

    /** multi method */
    #[Attr]
    abstract protected function b();

    /**
     * two
     * lines
     */
    function c() {}

    /** padded */
    public $d;

    /**
     */
    public $e;

    /** */
    public $f;
}

/** function */
function f() {}

/** multi function */
function g() {}

/** enum */
enum E
{
    /** case */
    case A;
    /** multi case */
    case B;
}

/** other */
$x = 1;

/** other multi */
$y = /** inline */ fn () => 1;

/** fn */
fn () => 1;

/** interface */
interface I {
    /** multi const */
    const X = 1;
    /** @return int */
    public function m();
}
/** crlf */\r
trait T {}
"
    );
}

#[test]
fn phpdoc_line_span_all_multi() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer"#,
            r#"{"class": "multi", "trait_import": "multi", "const": "multi", "property": "multi", "method": "multi", "case": "multi", "function": "multi", "other": "multi"}"#,
            PHPDOC_LINE_SPAN_ALL_SINGLE_INPUT,
        ),
        "<?php
/**
 * class
 */
#[Attr]
final class A
{
    /**
     * trait
     */
    use T;

    /**
     * const
     */
    public const A = 1;

    /**
     * const2
     */
    const B = 1;

    /**
     * prop
     */
    public ?int $a;

    /**
     * prop2
     */
    var $b;

    /**
     * prop3
     */
    private static \\Foo|Bar $c;

    /**
     * method
     */
    public function a()
    {
        /**
         * other in body
         */
        $x = 1;
        /**
         * other multi
         */
        $y = function () {
            /**
             * in closure
             */
            return 1;
        };
    }

    /**
     * multi method
     */
    #[Attr]
    abstract protected function b();

    /**
     * two
     * lines
     */
    function c() {}

    /**
     *
     * padded
     *
     */
    public $d;

    /**
     */
    public $e;

    /**
     *
     */
    public $f;
}

/**
 * function
 */
function f() {}

/**
 * multi function
 */
function g() {}

/**
 * enum
 */
enum E
{
    /**
     * case
     */
    case A;
    /**
     * multi case
     */
    case B;
}

/**
 * other
 */
$x = 1;

/**
 * other multi
 */
$y = /**
 * inline
 */ fn () => 1;

/**
 * fn
 */
fn () => 1;

/**
 * interface
 */
interface I {
    /**
     * multi const
     */
    const X = 1;
    /**
     * @return int
     */
    public function m();
}
/**\r
 * crlf\r
 */\r
trait T {}
"
    );
}

#[test]
fn phpdoc_line_span_property_single() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer"#,
            r#"{"property": "single"}"#,
            PHPDOC_LINE_SPAN_ALL_SINGLE_INPUT,
        ),
        "<?php
/**
 * class
 */
#[Attr]
final class A
{
    /** trait */
    use T;

    /**
     * const
     */
    public const A = 1;

    /**
     * const2
     */
    const B = 1;

    /** prop */
    public ?int $a;

    /** prop2 */
    var $b;

    /** prop3 */
    private static \\Foo|Bar $c;

    /**
     * method
     */
    public function a()
    {
        /** other in body */
        $x = 1;
        /**
         * other multi
         */
        $y = function () {
            /** in closure */
            return 1;
        };
    }

    /**
     * multi method
     */
    #[Attr]
    abstract protected function b();

    /**
     * two
     * lines
     */
    function c() {}

    /** padded */
    public $d;

    /**
     */
    public $e;

    /** */
    public $f;
}

/**
 * function
 */
function f() {}

/**
 * multi function
 */
function g() {}

/**
 * enum
 */
enum E
{
    /**
     * case
     */
    case A;
    /**
     * multi case
     */
    case B;
}

/** other */
$x = 1;

/**
 * other multi
 */
$y = /**
 * inline
 */ fn () => 1;

/**
 * fn
 */
fn () => 1;

/**
 * interface
 */
interface I {
    /**
     * multi const
     */
    const X = 1;
    /**
     * @return int
     */
    public function m();
}
/**\r
 * crlf\r
 */\r
trait T {}
"
    );
}

#[test]
fn phpdoc_line_span_method_single_const_null() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer"#,
            r#"{"method": "single", "const": null}"#,
            PHPDOC_LINE_SPAN_ALL_SINGLE_INPUT,
        ),
        "<?php
/**
 * class
 */
#[Attr]
final class A
{
    /** trait */
    use T;

    /** const */
    public const A = 1;

    /** const2 */
    const B = 1;

    /**
     * prop
     */
    public ?int $a;

    /**
     * prop2
     */
    var $b;

    /**
     * prop3
     */
    private static \\Foo|Bar $c;

    /** method */
    public function a()
    {
        /** other in body */
        $x = 1;
        /**
         * other multi
         */
        $y = function () {
            /** in closure */
            return 1;
        };
    }

    /** multi method */
    #[Attr]
    abstract protected function b();

    /**
     * two
     * lines
     */
    function c() {}

    /**
     *
     * padded
     *
     */
    public $d;

    /**
     */
    public $e;

    /**
     *
     */
    public $f;
}

/**
 * function
 */
function f() {}

/**
 * multi function
 */
function g() {}

/**
 * enum
 */
enum E
{
    /**
     * case
     */
    case A;
    /**
     * multi case
     */
    case B;
}

/** other */
$x = 1;

/**
 * other multi
 */
$y = /**
 * inline
 */ fn () => 1;

/**
 * fn
 */
fn () => 1;

/**
 * interface
 */
interface I {
    /**
     * multi const
     */
    const X = 1;
    /** @return int */
    public function m();
}
/**\r
 * crlf\r
 */\r
trait T {}
"
    );
}

#[test]
fn phpdoc_line_span_other_multi() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer"#,
            r#"{"other": "multi"}"#,
            PHPDOC_LINE_SPAN_ALL_SINGLE_INPUT,
        ),
        "<?php
/**
 * class
 */
#[Attr]
final class A
{
    /** trait */
    use T;

    /**
     * const
     */
    public const A = 1;

    /**
     * const2
     */
    const B = 1;

    /**
     * prop
     */
    public ?int $a;

    /**
     * prop2
     */
    var $b;

    /**
     * prop3
     */
    private static \\Foo|Bar $c;

    /**
     * method
     */
    public function a()
    {
        /**
         * other in body
         */
        $x = 1;
        /**
         * other multi
         */
        $y = function () {
            /**
             * in closure
             */
            return 1;
        };
    }

    /**
     * multi method
     */
    #[Attr]
    abstract protected function b();

    /**
     * two
     * lines
     */
    function c() {}

    /**
     *
     * padded
     *
     */
    public $d;

    /**
     */
    public $e;

    /**
     *
     */
    public $f;
}

/**
 * function
 */
function f() {}

/**
 * multi function
 */
function g() {}

/**
 * enum
 */
enum E
{
    /**
     * case
     */
    case A;
    /**
     * multi case
     */
    case B;
}

/**
 * other
 */
$x = 1;

/**
 * other multi
 */
$y = /**
 * inline
 */ fn () => 1;

/**
 * fn
 */
fn () => 1;

/**
 * interface
 */
interface I {
    /**
     * multi const
     */
    const X = 1;
    /**
     * @return int
     */
    public function m();
}
/**\r
 * crlf\r
 */\r
trait T {}
"
    );
}

#[test]
fn phpdoc_line_span_trait_import_and_case() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer"#,
            r#"{"trait_import": "multi", "case": "single", "class": "single"}"#,
            PHPDOC_LINE_SPAN_ALL_SINGLE_INPUT,
        ),
        "<?php
/** class */
#[Attr]
final class A
{
    /**
     * trait
     */
    use T;

    /**
     * const
     */
    public const A = 1;

    /**
     * const2
     */
    const B = 1;

    /**
     * prop
     */
    public ?int $a;

    /**
     * prop2
     */
    var $b;

    /**
     * prop3
     */
    private static \\Foo|Bar $c;

    /**
     * method
     */
    public function a()
    {
        /** other in body */
        $x = 1;
        /**
         * other multi
         */
        $y = function () {
            /** in closure */
            return 1;
        };
    }

    /**
     * multi method
     */
    #[Attr]
    abstract protected function b();

    /**
     * two
     * lines
     */
    function c() {}

    /**
     *
     * padded
     *
     */
    public $d;

    /**
     */
    public $e;

    /**
     *
     */
    public $f;
}

/**
 * function
 */
function f() {}

/**
 * multi function
 */
function g() {}

/** enum */
enum E
{
    /** case */
    case A;
    /** multi case */
    case B;
}

/** other */
$x = 1;

/**
 * other multi
 */
$y = /**
 * inline
 */ fn () => 1;

/**
 * fn
 */
fn () => 1;

/** interface */
interface I {
    /**
     * multi const
     */
    const X = 1;
    /**
     * @return int
     */
    public function m();
}
/** crlf */\r
trait T {}
"
    );
}

#[test]
fn phpdoc_line_span_invalid_values() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocLineSpanFixer"#,
            r#"{"class": "one", "method": 1, "property": true, "const": "Multi"}"#,
            PHPDOC_LINE_SPAN_ALL_SINGLE_INPUT,
        ),
        "<?php
/** class */
#[Attr]
final class A
{
    /** trait */
    use T;

    /** const */
    public const A = 1;

    /** const2 */
    const B = 1;

    /** prop */
    public ?int $a;

    /** prop2 */
    var $b;

    /** prop3 */
    private static \\Foo|Bar $c;

    /** method */
    public function a()
    {
        /** other in body */
        $x = 1;
        /**
         * other multi
         */
        $y = function () {
            /** in closure */
            return 1;
        };
    }

    /**
     * multi method
     */
    #[Attr]
    abstract protected function b();

    /**
     * two
     * lines
     */
    function c() {}

    /**
     *
     * padded
     *
     */
    public $d;

    /**
     */
    public $e;

    /** */
    public $f;
}

/**
 * function
 */
function f() {}

/**
 * multi function
 */
function g() {}

/** enum */
enum E
{
    /**
     * case
     */
    case A;
    /**
     * multi case
     */
    case B;
}

/** other */
$x = 1;

/**
 * other multi
 */
$y = /**
 * inline
 */ fn () => 1;

/**
 * fn
 */
fn () => 1;

/** interface */
interface I {
    /**
     * multi const
     */
    const X = 1;
    /**
     * @return int
     */
    public function m();
}
/**\r
 * crlf\r
 */\r
trait T {}
"
    );
}

const PHPDOC_NO_ALIAS_TAG_REPLACEMENTS_CUSTOM_INPUT: &str = r#"<?php
/**
 * @type int
 * @link http://a
 * @property-read int $a
 * @property-write int $b
 * @property int $c
 * @foo x
 * @foobar y
 * {@link z} and {@foo} and @foo} and @foo}x
 * 'quoted @foo' @foo "q @link" @link
 * @Foo @FOO
 */
class A {}
/** @foo a @link b */
$x = 1;
/* @foo */
"#;

#[test]
fn phpdoc_no_alias_tag_replacements_custom() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocNoAliasTagFixer"#,
            r#"{"replacements": {"foo": "bar"}}"#,
            PHPDOC_NO_ALIAS_TAG_REPLACEMENTS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * @type int
 * @link http://a
 * @property-read int $a
 * @property-write int $b
 * @property int $c
 * @bar x
 * @barbar y
 * {@link z} and {@foo} and @foo} and @foo}x
 * 'quoted @foo' @bar "q @link" @link
 * @Foo @FOO
 */
class A {}
/** @bar a @link b */
$x = 1;
/* @foo */
"#
    );
}

#[test]
fn phpdoc_no_alias_tag_replacements_prefixes() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocNoAliasTagFixer"#,
            r#"{"replacements": {"foo": "bar", "foobar": "baz", "link": "see", "property": "prop"}}"#,
            PHPDOC_NO_ALIAS_TAG_REPLACEMENTS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * @type int
 * @see http://a
 * @prop-read int $a
 * @prop-write int $b
 * @prop int $c
 * @bar x
 * @baz y
 * {@link z} and {@foo} and @foo} and @foo}x
 * 'quoted @foo' @bar "q @link" @see
 * @Foo @FOO
 */
class A {}
/** @bar a @see b */
$x = 1;
/* @foo */
"#
    );
}

#[test]
fn phpdoc_no_alias_tag_replacements_default_like() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocNoAliasTagFixer"#,
            r#"{"replacements": {"property-read": "property", "property-write": "property", "type": "var", "link": "see"}}"#,
            PHPDOC_NO_ALIAS_TAG_REPLACEMENTS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * @var int
 * @see http://a
 * @property int $a
 * @property int $b
 * @property int $c
 * @foo x
 * @foobar y
 * {@link z} and {@foo} and @foo} and @foo}x
 * 'quoted @foo' @foo "q @link" @see
 * @Foo @FOO
 */
class A {}
/** @foo a @see b */
$x = 1;
/* @foo */
"#
    );
}

#[test]
fn phpdoc_no_alias_tag_replacements_empty_object() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocNoAliasTagFixer"#,
            r#"{"replacements": {}}"#,
            PHPDOC_NO_ALIAS_TAG_REPLACEMENTS_CUSTOM_INPUT,
        ),
        PHPDOC_NO_ALIAS_TAG_REPLACEMENTS_CUSTOM_INPUT
    );
}

#[test]
fn phpdoc_no_alias_tag_replacements_empty_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocNoAliasTagFixer"#,
            r#"{"replacements": []}"#,
            PHPDOC_NO_ALIAS_TAG_REPLACEMENTS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * @var int
 * @see http://a
 * @property int $a
 * @property int $b
 * @property int $c
 * @foo x
 * @foobar y
 * {@link z} and {@foo} and @foo} and @foo}x
 * 'quoted @foo' @foo "q @link" @see
 * @Foo @FOO
 */
class A {}
/** @foo a @see b */
$x = 1;
/* @foo */
"#
    );
}

#[test]
fn phpdoc_no_alias_tag_replacements_not_strings() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocNoAliasTagFixer"#,
            r#"{"replacements": {"foo": 1, "link": "url", "type": null}}"#,
            PHPDOC_NO_ALIAS_TAG_REPLACEMENTS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * @type int
 * @url http://a
 * @property-read int $a
 * @property-write int $b
 * @property int $c
 * @foo x
 * @foobar y
 * {@link z} and {@foo} and @foo} and @foo}x
 * 'quoted @foo' @foo "q @link" @url
 * @Foo @FOO
 */
class A {}
/** @foo a @url b */
$x = 1;
/* @foo */
"#
    );
}

#[test]
fn phpdoc_no_alias_tag_replacements_not_an_object() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocNoAliasTagFixer"#,
            r#"{"replacements": "foo"}"#,
            PHPDOC_NO_ALIAS_TAG_REPLACEMENTS_CUSTOM_INPUT,
        ),
        r#"<?php
/**
 * @var int
 * @see http://a
 * @property int $a
 * @property int $b
 * @property int $c
 * @foo x
 * @foobar y
 * {@link z} and {@foo} and @foo} and @foo}x
 * 'quoted @foo' @foo "q @link" @see
 * @Foo @FOO
 */
class A {}
/** @foo a @see b */
$x = 1;
/* @foo */
"#
    );
}

#[test]
fn php_unit_test_annotation_style_annotation_one_line_docs() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestAnnotationFixer"#,
            r#"{"style": "annotation"}"#,
            r#"<?php
class ATest extends TestCase {
    /** @depends testFoo */
    function testA() {}
    /** */
    function testB() {}
    /***/
    function testC() {}
    /**   text  here   */
    function testD() {}
    /** @test text */
    function testE() {}
    /** * @test */
    function testF() {}
    /** @tests */
    function testG() {}
    /** @testdox x */
    function g2() {}
}
"#,
        ),
        r#"<?php
class ATest extends TestCase {
    /**
     * @depends foo
     *
     * @test
     */
    function a() {}
    /**
     * *
     *
     * @test
     */
    function b() {}
    /***/
    /**
     * @test
     */
    function c() {}
    /**
     *   text  here
     *
     * @test
     */
    function d() {}
    /** @test text */
    function testE() {}
    /** * @test */
    function testF() {}
    /**
     * @tests
     *
     * @test
     */
    function g() {}
    /**
     * @testdox x
     *
     * @test
     */
    function g2() {}
}
"#
    );
}

#[test]
fn php_unit_test_annotation_style_annotation_places() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitTestAnnotationFixer"#,
            r#"{"style": "annotation"}"#,
            r#"<?php
class ATest extends TestCase
{
    use T;
    function testFirst() {}
    #[A] #[B]
    function testAttrs() {}
    #[A]
    /** doc */
    function testDocAfterAttr() {}
    /** doc */
    #[A]
    function testDocBeforeAttr() {}
    public
    function testSplit() {}
    /* block */
    function testBlock() {}
    # hash
    function testHash() {}
    function testOneLine() {} function testSameLine() {}
}
class BTest extends TestCase { /** a */ function testA() {} }
"#,
        ),
        r#"<?php
class ATest extends TestCase
{
    use T;
    /**
     * @test
     */
    function first() {}
    /**
     * @test
     */
    #[A] #[B]
    function attrs() {}
    #[A]
    /**
     * doc
     *
     * @test
     */
    function docAfterAttr() {}
    /**
     * doc
     *
     * @test
     */
    #[A]
    function docBeforeAttr() {}
    /**
     * @test
     */
    public
    function split() {}
    /* block */
    /**
     * @test
     */
    function block() {}
    # hash
    /**
     * @test
     */
    function hash() {}
    /**
     * @test
     */
    function oneLine() {} /**
     * @test
     */
    function sameLine() {}
}
class BTest extends TestCase { /**
 * a
 *
 * @test
 */ function a() {} }
"#
    );
}

#[test]
fn phpdoc_add_missing_param_annotation_typed_too_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocAddMissingParamAnnotationFixer"#,
            r#"{"only_untyped": false}"#,
            r#"<?php
/**
 * a
 */
function a(?int ...$a) {}
/**
 * a
 */
function b(int &...$a) {}
/**
 * a
 */
function c(&...$a) {}
/**
 * a
 */
function d(int|string|null $a = null, ?A $b = Null, A $c = \null, array $d = [null], $e = array($x, 1), string $f = 'a' . 'b', $g = A::B, int $h = -1, static fn () => 1) {}
/**
 * @param int|string|null $a x
 * continues $zz
 * @param A $c
 * @return int
 */
function e(int|string|null $a, B $b, A $c, array|\Traversable $zz) {}
/**
 * @param string
 * @param $q
 */
function f(string $q, int $r,) {}
/**
 * @inheritDoc
 */
function g(int $a) {}
/**
 * x
 */
function &h(int $a) {}
/**
 * x
 */
final public static function i(self|static $a, parent $b, iterable $c = [], callable|\Closure $d = null) {}
/**
 * x
 */
$f = fn (int $a) => 1;
/**
 * x
 */
$g = static function (int $a) use ($b) {};
	/**
	 * tabs
	 */
	function j(int $a) {}
/**
 * x */
function k(int $a) {}
"#,
        ),
        r#"<?php
/**
 * a
 * @param ?int[] $a
 */
function a(?int ...$a) {}
/**
 * a
 * @param int[] $a
 */
function b(int &...$a) {}
/**
 * a
 * @param array $a
 */
function c(&...$a) {}
/**
 * a
 * @param null|int|string|null $a
 * @param ?A $b
 * @param A $c
 * @param array $d
 * @param mixed $e
 * @param string $f
 * @param mixed $g
 * @param int $h
 * @param staticfn()=>1 
 */
function d(int|string|null $a = null, ?A $b = Null, A $c = \null, array $d = [null], $e = array($x, 1), string $f = 'a' . 'b', $g = A::B, int $h = -1, static fn () => 1) {}
/**
 * @param int|string|null $a x
 * continues $zz
 * @param A $c
 * @param B $b
 * @param array|\Traversable $zz
 * @return int
 */
function e(int|string|null $a, B $b, A $c, array|\Traversable $zz) {}
/**
 * @param string
 * @param $q
 * @param int $r
 */
function f(string $q, int $r,) {}
/**
 * @inheritDoc
 */
function g(int $a) {}
/**
 * x
 * @param int $a
 */
function &h(int $a) {}
/**
 * x
 * @param self|static $a
 * @param parent $b
 * @param iterable $c
 * @param null|callable|\Closure $d
 */
final public static function i(self|static $a, parent $b, iterable $c = [], callable|\Closure $d = null) {}
/**
 * x
 */
$f = fn (int $a) => 1;
/**
 * x
 */
$g = static function (int $a) use ($b) {};
	/**
	 * tabs
	 * @param int $a
	 */
	function j(int $a) {}
/**
 * @param int $a
 * x */
function k(int $a) {}
"#
    );
}

const PHPDOC_ORDER_BY_VALUE_AUTHOR_INPUT: &str = r#"<?php
/**
 * @covers Foo
 * @covers Bar
 * @author Zed
 * @author Adam
 * @throws Zeta
 * @throws Alpha
 * @uses \B
 * @uses \A
 * @method int zed(int $a)
 * @method static string alpha()
 * @property string $zoo
 * @property int $bar
 * @property-read B $b
 * @property-read A $a
 */
final class MyTest extends \PHPUnit_Framework_TestCase
{}
"#;

#[test]
fn phpdoc_order_by_value_author() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderByValueFixer"#,
            r#"{"annotations": ["author"]}"#,
            PHPDOC_ORDER_BY_VALUE_AUTHOR_INPUT,
        ),
        r#"<?php
/**
 * @covers Foo
 * @covers Bar
 * @author Adam
 * @author Zed
 * @throws Zeta
 * @throws Alpha
 * @uses \B
 * @uses \A
 * @method int zed(int $a)
 * @method static string alpha()
 * @property string $zoo
 * @property int $bar
 * @property-read B $b
 * @property-read A $a
 */
final class MyTest extends \PHPUnit_Framework_TestCase
{}
"#
    );
}

#[test]
fn phpdoc_order_by_value_several() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderByValueFixer"#,
            r#"{"annotations": ["throws", "uses", "covers"]}"#,
            PHPDOC_ORDER_BY_VALUE_AUTHOR_INPUT,
        ),
        r#"<?php
/**
 * @covers Bar
 * @covers Foo
 * @author Zed
 * @author Adam
 * @throws Alpha
 * @throws Zeta
 * @uses \A
 * @uses \B
 * @method int zed(int $a)
 * @method static string alpha()
 * @property string $zoo
 * @property int $bar
 * @property-read B $b
 * @property-read A $a
 */
final class MyTest extends \PHPUnit_Framework_TestCase
{}
"#
    );
}

#[test]
fn phpdoc_order_by_value_method_and_property() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderByValueFixer"#,
            r#"{"annotations": ["method", "property", "property-read"]}"#,
            PHPDOC_ORDER_BY_VALUE_AUTHOR_INPUT,
        ),
        r#"<?php
/**
 * @covers Foo
 * @covers Bar
 * @author Zed
 * @author Adam
 * @throws Zeta
 * @throws Alpha
 * @uses \B
 * @uses \A
 * @method static string alpha()
 * @method int zed(int $a)
 * @property int $bar
 * @property string $zoo
 * @property-read A $a
 * @property-read B $b
 */
final class MyTest extends \PHPUnit_Framework_TestCase
{}
"#
    );
}

#[test]
fn phpdoc_order_by_value_empty_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderByValueFixer"#,
            r#"{"annotations": []}"#,
            PHPDOC_ORDER_BY_VALUE_AUTHOR_INPUT,
        ),
        PHPDOC_ORDER_BY_VALUE_AUTHOR_INPUT
    );
}

#[test]
fn phpdoc_order_by_value_not_a_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderByValueFixer"#,
            r#"{"annotations": "author"}"#,
            PHPDOC_ORDER_BY_VALUE_AUTHOR_INPUT,
        ),
        r#"<?php
/**
 * @covers Bar
 * @covers Foo
 * @author Zed
 * @author Adam
 * @throws Zeta
 * @throws Alpha
 * @uses \B
 * @uses \A
 * @method int zed(int $a)
 * @method static string alpha()
 * @property string $zoo
 * @property int $bar
 * @property-read B $b
 * @property-read A $a
 */
final class MyTest extends \PHPUnit_Framework_TestCase
{}
"#
    );
}

#[test]
fn phpdoc_order_by_value_mixed_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderByValueFixer"#,
            r#"{"annotations": ["author", 1, null]}"#,
            PHPDOC_ORDER_BY_VALUE_AUTHOR_INPUT,
        ),
        r#"<?php
/**
 * @covers Foo
 * @covers Bar
 * @author Adam
 * @author Zed
 * @throws Zeta
 * @throws Alpha
 * @uses \B
 * @uses \A
 * @method int zed(int $a)
 * @method static string alpha()
 * @property string $zoo
 * @property int $bar
 * @property-read B $b
 * @property-read A $a
 */
final class MyTest extends \PHPUnit_Framework_TestCase
{}
"#
    );
}

#[test]
fn phpdoc_order_by_value_case() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderByValueFixer"#,
            r#"{"annotations": ["Author", "THROWS"]}"#,
            r#"<?php
/**
 * @AUTHOR b
 * @author A
 * @throws
 * @throws b
 * @throws  a
 * @throwsX b
 * @throwsX a
 */
function f() {}
"#,
        ),
        r#"<?php
/**
 * @author A
 * @AUTHOR b
 * @throws
 * @throws  a
 * @throws b
 * @throwsX b
 * @throwsX a
 */
function f() {}
"#
    );
}

#[test]
fn phpdoc_order_by_value_property_write() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderByValueFixer"#,
            r#"{"annotations": ["property-write", "method"]}"#,
            r#"<?php
/**
 * @property-write int $b desc
 * @property-write $a
 * @property-write noDollar
 * @method b()
 * @method static int[] a ( $x )
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * @property-write $a
 * @property-write int $b desc
 * @property-write noDollar
 * @method static int[] a ( $x )
 * @method b()
 */
class A {}
"#
    );
}

const PHPDOC_RETURN_SELF_REFERENCE_THIS_ONLY_INPUT: &str = r#"<?php
class A
{
    /**
     * @return this
     */
    public function a() {}

    /**
     * @return @Self|$STATIC|null|Me some text
     */
    public function b() {}

    /**
     * @return $static
     * @return ME[]
     * @param this $a
     */
    public function c() {}
}
"#;

#[test]
fn phpdoc_return_self_reference_this_only() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocReturnSelfReferenceFixer"#,
            r#"{"replacements": {"this": "$this"}}"#,
            PHPDOC_RETURN_SELF_REFERENCE_THIS_ONLY_INPUT,
        ),
        r#"<?php
class A
{
    /**
     * @return $this
     */
    public function a() {}

    /**
     * @return @Self|$STATIC|null|Me some text
     */
    public function b() {}

    /**
     * @return $static
     * @return ME[]
     * @param this $a
     */
    public function c() {}
}
"#
    );
}

#[test]
fn phpdoc_return_self_reference_custom() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocReturnSelfReferenceFixer"#,
            r#"{"replacements": {"ME": "self", "$static": "static"}}"#,
            PHPDOC_RETURN_SELF_REFERENCE_THIS_ONLY_INPUT,
        ),
        r#"<?php
class A
{
    /**
     * @return this
     */
    public function a() {}

    /**
     * @return @Self|static|null|self some text
     */
    public function b() {}

    /**
     * @return static
     * @return ME[]
     * @param this $a
     */
    public function c() {}
}
"#
    );
}

#[test]
fn phpdoc_return_self_reference_empty() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocReturnSelfReferenceFixer"#,
            r#"{"replacements": {}}"#,
            PHPDOC_RETURN_SELF_REFERENCE_THIS_ONLY_INPUT,
        ),
        PHPDOC_RETURN_SELF_REFERENCE_THIS_ONLY_INPUT
    );
}

#[test]
fn phpdoc_return_self_reference_empty_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocReturnSelfReferenceFixer"#,
            r#"{"replacements": []}"#,
            PHPDOC_RETURN_SELF_REFERENCE_THIS_ONLY_INPUT,
        ),
        r#"<?php
class A
{
    /**
     * @return $this
     */
    public function a() {}

    /**
     * @return self|static|null|Me some text
     */
    public function b() {}

    /**
     * @return static
     * @return ME[]
     * @param this $a
     */
    public function c() {}
}
"#
    );
}

#[test]
fn phpdoc_return_self_reference_odd_values() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocReturnSelfReferenceFixer"#,
            r#"{"replacements": {"this": 1, "@self": "static", "$static": null}}"#,
            PHPDOC_RETURN_SELF_REFERENCE_THIS_ONLY_INPUT,
        ),
        r#"<?php
class A
{
    /**
     * @return this
     */
    public function a() {}

    /**
     * @return static|$STATIC|null|Me some text
     */
    public function b() {}

    /**
     * @return $static
     * @return ME[]
     * @param this $a
     */
    public function c() {}
}
"#
    );
}

#[test]
fn phpdoc_return_self_reference_not_a_map() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocReturnSelfReferenceFixer"#,
            r#"{"replacements": "this"}"#,
            PHPDOC_RETURN_SELF_REFERENCE_THIS_ONLY_INPUT,
        ),
        r#"<?php
class A
{
    /**
     * @return $this
     */
    public function a() {}

    /**
     * @return self|static|null|Me some text
     */
    public function b() {}

    /**
     * @return static
     * @return ME[]
     * @param this $a
     */
    public function c() {}
}
"#
    );
}

const PHPDOC_SCALAR_BOOLEAN_ONLY_INPUT: &str = r#"<?php
/**
 * @param integer $a
 * @param boolean|double $b
 * @param array<str, real> $c
 * @param callback $d
 * @return never-return
 * @return never-returns|no-return
 * @var Integer|Str
 */
function f($a, $b, $c, $d) {}
"#;

#[test]
fn phpdoc_scalar_boolean_only() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocScalarFixer"#,
            r#"{"types": ["boolean"]}"#,
            PHPDOC_SCALAR_BOOLEAN_ONLY_INPUT,
        ),
        r#"<?php
/**
 * @param integer $a
 * @param bool|double $b
 * @param array<str, real> $c
 * @param callback $d
 * @return never-return
 * @return never-returns|no-return
 * @var Integer|Str
 */
function f($a, $b, $c, $d) {}
"#
    );
}

#[test]
fn phpdoc_scalar_never_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocScalarFixer"#,
            r#"{"types": ["never-return", "never-returns", "no-return", "str"]}"#,
            PHPDOC_SCALAR_BOOLEAN_ONLY_INPUT,
        ),
        r#"<?php
/**
 * @param integer $a
 * @param boolean|double $b
 * @param array<string, real> $c
 * @param callback $d
 * @return never
 * @return never|never
 * @var Integer|Str
 */
function f($a, $b, $c, $d) {}
"#
    );
}

#[test]
fn phpdoc_scalar_all() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocScalarFixer"#,
            r#"{"types": ["boolean", "callback", "double", "integer", "never-return", "never-returns", "no-return", "real", "str"]}"#,
            PHPDOC_SCALAR_BOOLEAN_ONLY_INPUT,
        ),
        r#"<?php
/**
 * @param int $a
 * @param bool|float $b
 * @param array<string, float> $c
 * @param callable $d
 * @return never
 * @return never|never
 * @var Integer|Str
 */
function f($a, $b, $c, $d) {}
"#
    );
}

#[test]
fn phpdoc_scalar_empty() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocScalarFixer"#,
            r#"{"types": []}"#,
            PHPDOC_SCALAR_BOOLEAN_ONLY_INPUT,
        ),
        PHPDOC_SCALAR_BOOLEAN_ONLY_INPUT
    );
}

#[test]
fn phpdoc_scalar_unknown_and_odd() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocScalarFixer"#,
            r#"{"types": ["foo", "Integer", 3, "real"]}"#,
            PHPDOC_SCALAR_BOOLEAN_ONLY_INPUT,
        ),
        r#"<?php
/**
 * @param integer $a
 * @param boolean|double $b
 * @param array<str, float> $c
 * @param callback $d
 * @return never-return
 * @return never-returns|no-return
 * @var Integer|Str
 */
function f($a, $b, $c, $d) {}
"#
    );
}

#[test]
fn phpdoc_scalar_not_a_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocScalarFixer"#,
            r#"{"types": "integer"}"#,
            PHPDOC_SCALAR_BOOLEAN_ONLY_INPUT,
        ),
        r#"<?php
/**
 * @param int $a
 * @param bool|float $b
 * @param array<string, float> $c
 * @param callable $d
 * @return never-return
 * @return never-returns|no-return
 * @var Integer|Str
 */
function f($a, $b, $c, $d) {}
"#
    );
}

const PHPDOC_TAG_CASING_FOO_INPUT: &str = r#"<?php
/**
 * @inheritdoc
 * {@INHERITDOC} and @inheritdocs
 * @Foo bar @FOO, @foobar @foo_x @foo-x
 * @See x
 * @PARAM int $a
 */
function f($a) {}
"#;

#[test]
fn phpdoc_tag_casing_foo() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagCasingFixer"#,
            r#"{"tags": ["foo"]}"#,
            PHPDOC_TAG_CASING_FOO_INPUT,
        ),
        r#"<?php
/**
 * @inheritdoc
 * {@INHERITDOC} and @inheritdocs
 * @foo bar @foo, @foobar @foo_x @foo-x
 * @See x
 * @PARAM int $a
 */
function f($a) {}
"#
    );
}

#[test]
fn phpdoc_tag_casing_several() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagCasingFixer"#,
            r#"{"tags": ["see", "Param", "inheritDocs"]}"#,
            PHPDOC_TAG_CASING_FOO_INPUT,
        ),
        r#"<?php
/**
 * @inheritdoc
 * {@INHERITDOC} and @inheritDocs
 * @Foo bar @FOO, @foobar @foo_x @foo-x
 * @see x
 * @Param int $a
 */
function f($a) {}
"#
    );
}

#[test]
fn phpdoc_tag_casing_empty() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagCasingFixer"#,
            r#"{"tags": []}"#,
            PHPDOC_TAG_CASING_FOO_INPUT,
        ),
        PHPDOC_TAG_CASING_FOO_INPUT
    );
}

#[test]
fn phpdoc_tag_casing_not_a_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagCasingFixer"#,
            r#"{"tags": "foo"}"#,
            PHPDOC_TAG_CASING_FOO_INPUT,
        ),
        r#"<?php
/**
 * @inheritDoc
 * {@inheritDoc} and @inheritdocs
 * @Foo bar @FOO, @foobar @foo_x @foo-x
 * @See x
 * @PARAM int $a
 */
function f($a) {}
"#
    );
}

#[test]
fn phpdoc_tag_casing_odd_entries() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagCasingFixer"#,
            r#"{"tags": [1, "FOO", null, ""]}"#,
            PHPDOC_TAG_CASING_FOO_INPUT,
        ),
        r#"<?php
/**
 * @inheritdoc
 * {@INHERITDOC} and @inheritdocs
 * @FOO bar @FOO, @foobar @foo_x @FOO-x
 * @See x
 * @PARAM int $a
 */
function f($a) {}
"#
    );
}

#[test]
fn phpdoc_tag_casing_non_word_end() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagCasingFixer"#,
            r#"{"tags": ["foo-", "INHERITDOC}"]}"#,
            r#"<?php
/**
 * @Foo-x @FOO- x @Foo-
 * {@inheritdoc} {@inheritdoc}x
 */
function f($a) {}
"#,
        ),
        r#"<?php
/**
 * @foo-x @FOO- x @Foo-
 * {@inheritdoc} {@INHERITDOC}x
 */
function f($a) {}
"#
    );
}

const PHPDOC_TAG_NO_NAMED_ARGUMENTS_DESCRIPTION_INPUT: &str = r#"<?php

class A {}

/**
 * @internal
 */
final class B {}

#[Attribute]
final class C {}

#[\Attribute(Attribute::TARGET_CLASS)]
/** Doc */
class D {}

/**
 * @no-named-arguments old text
 */
interface E {}

#[Foo, Attribute]
/**
 * @no-named-arguments old
 */
trait F {}

enum G {}

$x = new class {};
"#;

#[test]
fn phpdoc_tag_no_named_arguments_description() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagNoNamedArgumentsFixer"#,
            r#"{"description": "Parameter names are not covered by BC promise."}"#,
            PHPDOC_TAG_NO_NAMED_ARGUMENTS_DESCRIPTION_INPUT,
        ),
        r#"<?php

/**
 * @no-named-arguments Parameter names are not covered by BC promise.
 */
class A {}

/**
 * @internal
 * @no-named-arguments Parameter names are not covered by BC promise.
 */
final class B {}

/**
 * @no-named-arguments Parameter names are not covered by BC promise.
 */
#[Attribute]
final class C {}

#[\Attribute(Attribute::TARGET_CLASS)]
/**
 * Doc
 * @no-named-arguments Parameter names are not covered by BC promise.
 */
class D {}

/**
 * @no-named-arguments Parameter names are not covered by BC promise.
 */
interface E {}

#[Foo, Attribute]
/**
 * @no-named-arguments Parameter names are not covered by BC promise.
 */
trait F {}

/**
 * @no-named-arguments Parameter names are not covered by BC promise.
 */
enum G {}

$x = new class {};
"#
    );
}

#[test]
fn phpdoc_tag_no_named_arguments_description_trimmed() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagNoNamedArgumentsFixer"#,
            r#"{"description": "  spaced out \t "}"#,
            PHPDOC_TAG_NO_NAMED_ARGUMENTS_DESCRIPTION_INPUT,
        ),
        r#"<?php

/**
 * @no-named-arguments   spaced out
 */
class A {}

/**
 * @internal
 * @no-named-arguments   spaced out
 */
final class B {}

/**
 * @no-named-arguments   spaced out
 */
#[Attribute]
final class C {}

#[\Attribute(Attribute::TARGET_CLASS)]
/**
 * Doc
 * @no-named-arguments   spaced out
 */
class D {}

/**
 * @no-named-arguments   spaced out
 */
interface E {}

#[Foo, Attribute]
/**
 * @no-named-arguments   spaced out
 */
trait F {}

/**
 * @no-named-arguments   spaced out
 */
enum G {}

$x = new class {};
"#
    );
}

#[test]
fn phpdoc_tag_no_named_arguments_keep_attributes() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagNoNamedArgumentsFixer"#,
            r#"{"fix_attribute": false}"#,
            PHPDOC_TAG_NO_NAMED_ARGUMENTS_DESCRIPTION_INPUT,
        ),
        r#"<?php

/**
 * @no-named-arguments
 */
class A {}

/**
 * @internal
 * @no-named-arguments
 */
final class B {}

#[Attribute]
final class C {}

#[\Attribute(Attribute::TARGET_CLASS)]
/** Doc */
class D {}

/**
 * @no-named-arguments
 */
interface E {}

#[Foo, Attribute]
/**
 * @no-named-arguments old
 */
trait F {}

/**
 * @no-named-arguments
 */
enum G {}

$x = new class {};
"#
    );
}

#[test]
fn phpdoc_tag_no_named_arguments_keep_internal() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagNoNamedArgumentsFixer"#,
            r#"{"fix_internal": false}"#,
            PHPDOC_TAG_NO_NAMED_ARGUMENTS_DESCRIPTION_INPUT,
        ),
        r#"<?php

/**
 * @no-named-arguments
 */
class A {}

/**
 * @internal
 */
final class B {}

/**
 * @no-named-arguments
 */
#[Attribute]
final class C {}

#[\Attribute(Attribute::TARGET_CLASS)]
/**
 * Doc
 * @no-named-arguments
 */
class D {}

/**
 * @no-named-arguments
 */
interface E {}

#[Foo, Attribute]
/**
 * @no-named-arguments
 */
trait F {}

/**
 * @no-named-arguments
 */
enum G {}

$x = new class {};
"#
    );
}

#[test]
fn phpdoc_tag_no_named_arguments_all() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagNoNamedArgumentsFixer"#,
            r#"{"description": "x", "fix_attribute": false, "fix_internal": false}"#,
            PHPDOC_TAG_NO_NAMED_ARGUMENTS_DESCRIPTION_INPUT,
        ),
        r#"<?php

/**
 * @no-named-arguments x
 */
class A {}

/**
 * @internal
 */
final class B {}

#[Attribute]
final class C {}

#[\Attribute(Attribute::TARGET_CLASS)]
/** Doc */
class D {}

/**
 * @no-named-arguments x
 */
interface E {}

#[Foo, Attribute]
/**
 * @no-named-arguments old
 */
trait F {}

/**
 * @no-named-arguments x
 */
enum G {}

$x = new class {};
"#
    );
}

#[test]
fn phpdoc_tag_no_named_arguments_explicit_defaults() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagNoNamedArgumentsFixer"#,
            r#"{"description": "", "fix_attribute": true, "fix_internal": true}"#,
            PHPDOC_TAG_NO_NAMED_ARGUMENTS_DESCRIPTION_INPUT,
        ),
        r#"<?php

/**
 * @no-named-arguments
 */
class A {}

/**
 * @internal
 * @no-named-arguments
 */
final class B {}

/**
 * @no-named-arguments
 */
#[Attribute]
final class C {}

#[\Attribute(Attribute::TARGET_CLASS)]
/**
 * Doc
 * @no-named-arguments
 */
class D {}

/**
 * @no-named-arguments
 */
interface E {}

#[Foo, Attribute]
/**
 * @no-named-arguments
 */
trait F {}

/**
 * @no-named-arguments
 */
enum G {}

$x = new class {};
"#
    );
}

#[test]
fn phpdoc_tag_no_named_arguments_odd_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagNoNamedArgumentsFixer"#,
            r#"{"description": 5, "fix_attribute": "no", "fix_internal": 0}"#,
            PHPDOC_TAG_NO_NAMED_ARGUMENTS_DESCRIPTION_INPUT,
        ),
        r#"<?php

/**
 * @no-named-arguments
 */
class A {}

/**
 * @internal
 * @no-named-arguments
 */
final class B {}

/**
 * @no-named-arguments
 */
#[Attribute]
final class C {}

#[\Attribute(Attribute::TARGET_CLASS)]
/**
 * Doc
 * @no-named-arguments
 */
class D {}

/**
 * @no-named-arguments
 */
interface E {}

#[Foo, Attribute]
/**
 * @no-named-arguments
 */
trait F {}

/**
 * @no-named-arguments
 */
enum G {}

$x = new class {};
"#
    );
}

const PHPDOC_TO_COMMENT_IGNORED_TAGS_INPUT: &str = r#"<?php
$first = true;

/** This should be a comment */
foreach ($x as $y) {
    /** @todo fix this */
    $sqlite->open($path);

    /** @Phpstan-Ignore-next-line */
    echo 1;

    /** has @todos and @fix-me. */
    echo 2;

    /** mail a@todo.com */
    echo 3;
}

function f() {
    /** @var int $a */
    return $a + 1;
}

function g() {
    /** nothing */
    return 1;
}
"#;

#[test]
fn phpdoc_to_comment_ignored_tags() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocToCommentFixer"#,
            r#"{"ignored_tags": ["todo"]}"#,
            PHPDOC_TO_COMMENT_IGNORED_TAGS_INPUT,
        ),
        r#"<?php
$first = true;

/* This should be a comment */
foreach ($x as $y) {
    /** @todo fix this */
    $sqlite->open($path);

    /* @Phpstan-Ignore-next-line */
    echo 1;

    /* has @todos and @fix-me. */
    echo 2;

    /** mail a@todo.com */
    echo 3;
}

function f() {
    /* @var int $a */
    return $a + 1;
}

function g() {
    /* nothing */
    return 1;
}
"#
    );
}

#[test]
fn phpdoc_to_comment_ignored_tags_case() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocToCommentFixer"#,
            r#"{"ignored_tags": ["TODO", "phpstan-ignore-next-line"]}"#,
            PHPDOC_TO_COMMENT_IGNORED_TAGS_INPUT,
        ),
        r#"<?php
$first = true;

/* This should be a comment */
foreach ($x as $y) {
    /** @todo fix this */
    $sqlite->open($path);

    /** @Phpstan-Ignore-next-line */
    echo 1;

    /* has @todos and @fix-me. */
    echo 2;

    /** mail a@todo.com */
    echo 3;
}

function f() {
    /* @var int $a */
    return $a + 1;
}

function g() {
    /* nothing */
    return 1;
}
"#
    );
}

#[test]
fn phpdoc_to_comment_ignored_tag_boundary() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocToCommentFixer"#,
            r#"{"ignored_tags": ["todos", "fix-me", "fix"]}"#,
            PHPDOC_TO_COMMENT_IGNORED_TAGS_INPUT,
        ),
        r#"<?php
$first = true;

/* This should be a comment */
foreach ($x as $y) {
    /* @todo fix this */
    $sqlite->open($path);

    /* @Phpstan-Ignore-next-line */
    echo 1;

    /** has @todos and @fix-me. */
    echo 2;

    /* mail a@todo.com */
    echo 3;
}

function f() {
    /* @var int $a */
    return $a + 1;
}

function g() {
    /* nothing */
    return 1;
}
"#
    );
}

#[test]
fn phpdoc_to_comment_allow_before_return() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocToCommentFixer"#,
            r#"{"allow_before_return_statement": true}"#,
            PHPDOC_TO_COMMENT_IGNORED_TAGS_INPUT,
        ),
        r#"<?php
$first = true;

/* This should be a comment */
foreach ($x as $y) {
    /* @todo fix this */
    $sqlite->open($path);

    /* @Phpstan-Ignore-next-line */
    echo 1;

    /* has @todos and @fix-me. */
    echo 2;

    /* mail a@todo.com */
    echo 3;
}

function f() {
    /** @var int $a */
    return $a + 1;
}

function g() {
    /** nothing */
    return 1;
}
"#
    );
}

#[test]
fn phpdoc_to_comment_both() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocToCommentFixer"#,
            r#"{"ignored_tags": ["todo", "var"], "allow_before_return_statement": true}"#,
            PHPDOC_TO_COMMENT_IGNORED_TAGS_INPUT,
        ),
        r#"<?php
$first = true;

/* This should be a comment */
foreach ($x as $y) {
    /** @todo fix this */
    $sqlite->open($path);

    /* @Phpstan-Ignore-next-line */
    echo 1;

    /* has @todos and @fix-me. */
    echo 2;

    /** mail a@todo.com */
    echo 3;
}

function f() {
    /** @var int $a */
    return $a + 1;
}

function g() {
    /** nothing */
    return 1;
}
"#
    );
}

#[test]
fn phpdoc_to_comment_explicit_defaults() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocToCommentFixer"#,
            r#"{"ignored_tags": [], "allow_before_return_statement": false}"#,
            PHPDOC_TO_COMMENT_IGNORED_TAGS_INPUT,
        ),
        r#"<?php
$first = true;

/* This should be a comment */
foreach ($x as $y) {
    /* @todo fix this */
    $sqlite->open($path);

    /* @Phpstan-Ignore-next-line */
    echo 1;

    /* has @todos and @fix-me. */
    echo 2;

    /* mail a@todo.com */
    echo 3;
}

function f() {
    /* @var int $a */
    return $a + 1;
}

function g() {
    /* nothing */
    return 1;
}
"#
    );
}

#[test]
fn phpdoc_to_comment_odd_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocToCommentFixer"#,
            r#"{"ignored_tags": "todo", "allow_before_return_statement": 1}"#,
            PHPDOC_TO_COMMENT_IGNORED_TAGS_INPUT,
        ),
        r#"<?php
$first = true;

/* This should be a comment */
foreach ($x as $y) {
    /* @todo fix this */
    $sqlite->open($path);

    /* @Phpstan-Ignore-next-line */
    echo 1;

    /* has @todos and @fix-me. */
    echo 2;

    /* mail a@todo.com */
    echo 3;
}

function f() {
    /* @var int $a */
    return $a + 1;
}

function g() {
    /* nothing */
    return 1;
}
"#
    );
}

#[test]
fn phpdoc_to_comment_tag_with_dash_end() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocToCommentFixer"#,
            r#"{"ignored_tags": ["foo-", "foo", "a\\b"]}"#,
            r#"<?php
$a = 1;
/** @foo- x */
echo 1;
/** @foo-- */
echo 2;
/** @a\b\ */
echo 3;
/** @foo_ */
echo 4;
"#,
        ),
        r#"<?php
$a = 1;
/** @foo- x */
echo 1;
/** @foo-- */
echo 2;
/** @a\b\ */
echo 3;
/* @foo_ */
echo 4;
"#
    );
}

const PHPDOC_TYPES_ORDER_ALPHA_NULL_ALWAYS_LAST_CI_INPUT: &str = r#"<?php
/**
 * @param string|null|int $a
 * @param null|Foo|bar|\Baz|?Qux $b
 * @param array<string|null|int, Zed|null|Abc> $c
 * @param Foo&Bar&\Abc $d
 * @param 10|9|1|2|"b"|'a' $e
 * @param aaa|AAA|Aaa|null|aAA $f
 * @return (B|null|A)[]|null|callable(Z|null|A): (Y|null|X)
 * @method string|null|int foo(B|null|A $x, null|Z|D $y)
 * @throws RuntimeException|LogicException|null
 */
function f($a, $b, $c, $d, $e, $f) {}
"#;

#[test]
fn phpdoc_types_order_alpha_null_always_last_ci() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesOrderFixer"#,
            r#"{"sort_algorithm": "alpha", "null_adjustment": "always_last", "case_sensitive": false}"#,
            PHPDOC_TYPES_ORDER_ALPHA_NULL_ALWAYS_LAST_CI_INPUT,
        ),
        r#"<?php
/**
 * @param int|string|null $a
 * @param bar|\Baz|Foo|?Qux|null $b
 * @param array<int|string|null, Abc|Zed|null> $c
 * @param \Abc&Bar&Foo $d
 * @param "b"|'a'|1|10|2|9 $e
 * @param aaa|AAA|Aaa|aAA|null $f
 * @return (A|B|null)[]|callable(A|Z|null): (X|Y|null)|null
 * @method int|string|null foo(A|B|null $x, D|Z|null $y)
 * @throws LogicException|RuntimeException|null
 */
function f($a, $b, $c, $d, $e, $f) {}
"#
    );
}

#[test]
fn phpdoc_types_order_alpha_null_none_cs() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesOrderFixer"#,
            r#"{"sort_algorithm": "alpha", "null_adjustment": "none", "case_sensitive": true}"#,
            PHPDOC_TYPES_ORDER_ALPHA_NULL_ALWAYS_LAST_CI_INPUT,
        ),
        r#"<?php
/**
 * @param int|null|string $a
 * @param \Baz|Foo|?Qux|bar|null $b
 * @param array<int|null|string, Abc|Zed|null> $c
 * @param \Abc&Bar&Foo $d
 * @param "b"|'a'|1|2|9|10 $e
 * @param AAA|Aaa|aAA|aaa|null $f
 * @return (A|B|null)[]|callable(A|Z|null): (X|Y|null)|null
 * @method int|null|string foo(A|B|null $x, D|Z|null $y)
 * @throws LogicException|RuntimeException|null
 */
function f($a, $b, $c, $d, $e, $f) {}
"#
    );
}

#[test]
fn phpdoc_types_order_none_null_always_first_cs() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesOrderFixer"#,
            r#"{"sort_algorithm": "none", "null_adjustment": "always_first", "case_sensitive": true}"#,
            PHPDOC_TYPES_ORDER_ALPHA_NULL_ALWAYS_LAST_CI_INPUT,
        ),
        r#"<?php
/**
 * @param null|string|int $a
 * @param null|Foo|bar|\Baz|?Qux $b
 * @param array<null|string|int, null|Zed|Abc> $c
 * @param Foo&Bar&\Abc $d
 * @param 10|9|1|2|"b"|'a' $e
 * @param null|aaa|AAA|Aaa|aAA $f
 * @return null|(null|B|A)[]|callable(null|Z|A): (null|Y|X)
 * @method null|string|int foo(null|B|A $x, null|Z|D $y)
 * @throws null|RuntimeException|LogicException
 */
function f($a, $b, $c, $d, $e, $f) {}
"#
    );
}

#[test]
fn phpdoc_types_order_none_null_always_last_ci() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesOrderFixer"#,
            r#"{"sort_algorithm": "none", "null_adjustment": "always_last", "case_sensitive": false}"#,
            PHPDOC_TYPES_ORDER_ALPHA_NULL_ALWAYS_LAST_CI_INPUT,
        ),
        r#"<?php
/**
 * @param string|int|null $a
 * @param Foo|bar|\Baz|?Qux|null $b
 * @param array<string|int|null, Zed|Abc|null> $c
 * @param Foo&Bar&\Abc $d
 * @param 10|9|1|2|"b"|'a' $e
 * @param aaa|AAA|Aaa|aAA|null $f
 * @return (B|A|null)[]|callable(Z|A|null): (Y|X|null)|null
 * @method string|int|null foo(B|A|null $x, Z|D|null $y)
 * @throws RuntimeException|LogicException|null
 */
function f($a, $b, $c, $d, $e, $f) {}
"#
    );
}

#[test]
fn phpdoc_types_order_only_case_sensitive() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesOrderFixer"#,
            r#"{"case_sensitive": true}"#,
            PHPDOC_TYPES_ORDER_ALPHA_NULL_ALWAYS_LAST_CI_INPUT,
        ),
        r#"<?php
/**
 * @param null|int|string $a
 * @param null|\Baz|Foo|?Qux|bar $b
 * @param array<null|int|string, null|Abc|Zed> $c
 * @param \Abc&Bar&Foo $d
 * @param "b"|'a'|1|2|9|10 $e
 * @param null|AAA|Aaa|aAA|aaa $f
 * @return null|callable(null|A|Z): (null|X|Y)|(null|A|B)[]
 * @method null|int|string foo(null|A|B $x, null|D|Z $y)
 * @throws null|LogicException|RuntimeException
 */
function f($a, $b, $c, $d, $e, $f) {}
"#
    );
}

#[test]
fn phpdoc_types_order_invalid_values() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesOrderFixer"#,
            r#"{"sort_algorithm": "foo", "null_adjustment": "last", "case_sensitive": "yes"}"#,
            PHPDOC_TYPES_ORDER_ALPHA_NULL_ALWAYS_LAST_CI_INPUT,
        ),
        r#"<?php
/**
 * @param null|int|string $a
 * @param null|bar|\Baz|Foo|?Qux $b
 * @param array<null|int|string, null|Abc|Zed> $c
 * @param \Abc&Bar&Foo $d
 * @param "b"|'a'|1|10|2|9 $e
 * @param null|aaa|AAA|Aaa|aAA $f
 * @return null|callable(null|A|Z): (null|X|Y)|(null|A|B)[]
 * @method null|int|string foo(null|A|B $x, null|D|Z $y)
 * @throws null|LogicException|RuntimeException
 */
function f($a, $b, $c, $d, $e, $f) {}
"#
    );
}

#[test]
fn phpdoc_types_order_numeric_strings() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesOrderFixer"#,
            r#"{"case_sensitive": true, "null_adjustment": "none"}"#,
            r#"<?php
/**
 * @param 10|9|-1|+3|1.5|1e1|null|a|B|0x1A|99999999999999999999|99999999999999999998|-99999999999999999999 $a
 * @param 1.0|1|01|.5|5.|1e400|2e400 $b
 */
function f($a, $b) {}
"#,
        ),
        r#"<?php
/**
 * @param -99999999999999999999|-1|1.5|+3|0x1A|9|10|1e1|99999999999999999998|99999999999999999999|B|a|null $a
 * @param .5|1.0|1|01|5.|1e400|2e400 $b
 */
function f($a, $b) {}
"#
    );
}

const PHPDOC_TYPES_SIMPLE_GROUP_INPUT: &str = r#"<?php
/**
 * @param Boolean|INTEGER|Double $a
 * @param STRING|Array<Int, Bool> $b
 * @param Mixed|Self|$THIS|Void $c
 * @return NULL|Callable|Iterable|Object|Float
 * @var Static|Parent|False|True|Resource|Scalar
 */
function f($a, $b, $c) {}
"#;

#[test]
fn phpdoc_types_simple_group() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer"#,
            r#"{"groups": ["simple"]}"#,
            PHPDOC_TYPES_SIMPLE_GROUP_INPUT,
        ),
        r#"<?php
/**
 * @param Boolean|INTEGER|Double $a
 * @param string|array<int, bool> $b
 * @param Mixed|Self|$THIS|Void $c
 * @return null|callable|iterable|object|float
 * @var Static|Parent|False|True|Resource|Scalar
 */
function f($a, $b, $c) {}
"#
    );
}

#[test]
fn phpdoc_types_alias_group() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer"#,
            r#"{"groups": ["alias"]}"#,
            PHPDOC_TYPES_SIMPLE_GROUP_INPUT,
        ),
        r#"<?php
/**
 * @param boolean|integer|double $a
 * @param STRING|Array<Int, Bool> $b
 * @param Mixed|Self|$THIS|Void $c
 * @return NULL|Callable|Iterable|Object|Float
 * @var Static|Parent|False|True|Resource|Scalar
 */
function f($a, $b, $c) {}
"#
    );
}

#[test]
fn phpdoc_types_meta_group() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer"#,
            r#"{"groups": ["meta"]}"#,
            PHPDOC_TYPES_SIMPLE_GROUP_INPUT,
        ),
        r#"<?php
/**
 * @param Boolean|INTEGER|Double $a
 * @param STRING|Array<Int, Bool> $b
 * @param mixed|self|$this|void $c
 * @return NULL|Callable|Iterable|Object|Float
 * @var static|parent|false|true|resource|scalar
 */
function f($a, $b, $c) {}
"#
    );
}

#[test]
fn phpdoc_types_exclude() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer"#,
            r#"{"exclude": ["string", "null", "self", "integer"]}"#,
            PHPDOC_TYPES_SIMPLE_GROUP_INPUT,
        ),
        r#"<?php
/**
 * @param boolean|INTEGER|double $a
 * @param STRING|array<int, bool> $b
 * @param mixed|Self|$this|void $c
 * @return NULL|callable|iterable|object|float
 * @var static|parent|false|true|resource|scalar
 */
function f($a, $b, $c) {}
"#
    );
}

#[test]
fn phpdoc_types_groups_and_exclude() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer"#,
            r#"{"groups": ["simple", "alias"], "exclude": ["int", "Bool", "mixed"]}"#,
            PHPDOC_TYPES_SIMPLE_GROUP_INPUT,
        ),
        r#"<?php
/**
 * @param boolean|integer|double $a
 * @param string|array<Int, bool> $b
 * @param Mixed|Self|$THIS|Void $c
 * @return null|callable|iterable|object|float
 * @var Static|Parent|False|True|Resource|Scalar
 */
function f($a, $b, $c) {}
"#
    );
}

#[test]
fn phpdoc_types_no_groups() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer"#,
            r#"{"groups": []}"#,
            PHPDOC_TYPES_SIMPLE_GROUP_INPUT,
        ),
        PHPDOC_TYPES_SIMPLE_GROUP_INPUT
    );
}

#[test]
fn phpdoc_types_unknown_group() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer"#,
            r#"{"groups": ["foo", "meta", 5]}"#,
            PHPDOC_TYPES_SIMPLE_GROUP_INPUT,
        ),
        r#"<?php
/**
 * @param Boolean|INTEGER|Double $a
 * @param STRING|Array<Int, Bool> $b
 * @param mixed|self|$this|void $c
 * @return NULL|Callable|Iterable|Object|Float
 * @var static|parent|false|true|resource|scalar
 */
function f($a, $b, $c) {}
"#
    );
}

#[test]
fn phpdoc_types_odd_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTypesFixer"#,
            r#"{"groups": "simple", "exclude": "string"}"#,
            PHPDOC_TYPES_SIMPLE_GROUP_INPUT,
        ),
        r#"<?php
/**
 * @param boolean|integer|double $a
 * @param string|array<int, bool> $b
 * @param mixed|self|$this|void $c
 * @return null|callable|iterable|object|float
 * @var static|parent|false|true|resource|scalar
 */
function f($a, $b, $c) {}
"#
    );
}

const RETURN_ASSIGNMENT_SKIP_NAMED_VAR_TAGS_INPUT: &str = r#"<?php
function a() {
    /** @var int $a */
    $a = foo();

    return $a;
}

function b() {
    /** @var int */
    $a = foo();

    return $a;
}

function c() {
    /** @psalm-var list<int> $b */
    $a = foo();
    return $a;
}

function d() {
    /** @phpstan-var int $a */
    $a = foo();
    return $a;
}

function e() {
    /** @variable $a */
    $a = foo();
    return $a;
}

/** @var int $a */
function f() {
    $a = foo();
    return $a;
}

function g() {
    /** @var int $9 and @see $a */
    $a = foo();
    return $a;
}

function h() {
    /** @var int $x */
    $x = 1;
    /** note */
    $a = foo();
    return $a;
}
"#;

#[test]
fn return_assignment_skip_named_var_tags() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ReturnNotation\ReturnAssignmentFixer"#,
            r#"{"skip_named_var_tags": true}"#,
            RETURN_ASSIGNMENT_SKIP_NAMED_VAR_TAGS_INPUT,
        ),
        r#"<?php
function a() {
    /** @var int $a */
    $a = foo();

    return $a;
}

function b() {
    /** @var int */
    return foo();
}

function c() {
    /** @psalm-var list<int> $b */
    $a = foo();
    return $a;
}

function d() {
    /** @phpstan-var int $a */
    $a = foo();
    return $a;
}

function e() {
    /** @variable $a */
    return foo();
}

/** @var int $a */
function f() {
    return foo();
}

function g() {
    /** @var int $9 and @see $a */
    return foo();
}

function h() {
    /** @var int $x */
    $x = 1;
    /** note */
    return foo();
}
"#
    );
}

#[test]
fn return_assignment_keep_named_var_tags_off() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ReturnNotation\ReturnAssignmentFixer"#,
            r#"{"skip_named_var_tags": false}"#,
            RETURN_ASSIGNMENT_SKIP_NAMED_VAR_TAGS_INPUT,
        ),
        r#"<?php
function a() {
    /** @var int $a */
    return foo();
}

function b() {
    /** @var int */
    return foo();
}

function c() {
    /** @psalm-var list<int> $b */
    return foo();
}

function d() {
    /** @phpstan-var int $a */
    return foo();
}

function e() {
    /** @variable $a */
    return foo();
}

/** @var int $a */
function f() {
    return foo();
}

function g() {
    /** @var int $9 and @see $a */
    return foo();
}

function h() {
    /** @var int $x */
    $x = 1;
    /** note */
    return foo();
}
"#
    );
}

#[test]
fn return_assignment_odd_type() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ReturnNotation\ReturnAssignmentFixer"#,
            r#"{"skip_named_var_tags": "yes"}"#,
            RETURN_ASSIGNMENT_SKIP_NAMED_VAR_TAGS_INPUT,
        ),
        r#"<?php
function a() {
    /** @var int $a */
    return foo();
}

function b() {
    /** @var int */
    return foo();
}

function c() {
    /** @psalm-var list<int> $b */
    return foo();
}

function d() {
    /** @phpstan-var int $a */
    return foo();
}

function e() {
    /** @variable $a */
    return foo();
}

/** @var int $a */
function f() {
    return foo();
}

function g() {
    /** @var int $9 and @see $a */
    return foo();
}

function h() {
    /** @var int $x */
    $x = 1;
    /** note */
    return foo();
}
"#
    );
}

#[test]
fn return_assignment_nested_function() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ReturnNotation\ReturnAssignmentFixer"#,
            r#"{"skip_named_var_tags": true}"#,
            r#"<?php
function a() {
    $f = function () {
        /** @var Foo $b */
        $b = bar();
        return $b;
    };
    /** @var callable */
    $c = $f;
    return $c;
}
"#,
        ),
        r#"<?php
function a() {
    $f = function () {
        /** @var Foo $b */
        $b = bar();
        return $b;
    };
    /** @var callable */
    return $f;
}
"#
    );
}

#[test]
fn declare_strict_types_remove() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"strategy": "remove"}"#,
            r#"<?php

declare(strict_types=1);

namespace A;

class B {}
"#,
        ),
        r#"<?php



namespace A;

class B {}
"#
    );
}

#[test]
fn declare_strict_types_remove_first_of_two() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"strategy": "remove"}"#,
            r#"<?php declare(strict_types=1, ticks=1);
echo 1;
"#,
        ),
        r#"<?php declare(ticks=1);
echo 1;
"#
    );
}

#[test]
fn declare_strict_types_remove_last_of_two() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"strategy": "remove"}"#,
            r#"<?php declare(ticks=1,   strict_types=1);
echo 1;
"#,
        ),
        r#"<?php declare(ticks=1);
echo 1;
"#
    );
}

#[test]
fn declare_strict_types_remove_middle() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"strategy": "remove"}"#,
            r#"<?php
// c
declare(ticks=1, STRICT_TYPES=0, encoding='UTF-8');

namespace A;
"#,
        ),
        r#"<?php
// c
declare(ticks=1, encoding='UTF-8');

namespace A;
"#
    );
}

#[test]
fn declare_strict_types_remove_missing() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"strategy": "remove"}"#,
            r#"<?php
echo 1;
"#,
        ),
        r#"<?php
echo 1;
"#
    );
}

const DECLARE_STRICT_TYPES_ADD_WHEN_MISSING_KEEPS_VALUE_INPUT: &str = r#"<?php
declare(STRICT_TYPES=0);
echo 1;
"#;

#[test]
fn declare_strict_types_add_when_missing_keeps_value() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"strategy": "add_when_missing"}"#,
            DECLARE_STRICT_TYPES_ADD_WHEN_MISSING_KEEPS_VALUE_INPUT,
        ),
        r#"<?php
declare(strict_types=0);
echo 1;
"#
    );
}

#[test]
fn declare_strict_types_add_when_missing_adds() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"strategy": "add_when_missing"}"#,
            r#"<?php

echo 1;
"#,
        ),
        r#"<?php declare(strict_types=1);

echo 1;
"#
    );
}

#[test]
fn declare_strict_types_enforce() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"strategy": "enforce"}"#,
            DECLARE_STRICT_TYPES_ADD_WHEN_MISSING_KEEPS_VALUE_INPUT,
        ),
        r#"<?php
declare(strict_types=1);
echo 1;
"#
    );
}

#[test]
fn declare_strict_types_preserve_existing_declaration() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"preserve_existing_declaration": true}"#,
            DECLARE_STRICT_TYPES_ADD_WHEN_MISSING_KEEPS_VALUE_INPUT,
        ),
        r#"<?php
declare(strict_types=0);
echo 1;
"#
    );
}

const DECLARE_STRICT_TYPES_PRESERVE_EXISTING_DECLARATION_OFF_INPUT: &str = r#"<?php
declare(strict_types=0);
echo 1;
"#;

#[test]
fn declare_strict_types_preserve_existing_declaration_off() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"preserve_existing_declaration": false}"#,
            DECLARE_STRICT_TYPES_PRESERVE_EXISTING_DECLARATION_OFF_INPUT,
        ),
        r#"<?php
declare(strict_types=1);
echo 1;
"#
    );
}

#[test]
fn declare_strict_types_preserve_does_not_override_remove() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"strategy": "remove", "preserve_existing_declaration": true}"#,
            DECLARE_STRICT_TYPES_PRESERVE_EXISTING_DECLARATION_OFF_INPUT,
        ),
        r#"<?php

echo 1;
"#
    );
}

#[test]
fn declare_strict_types_unknown_strategy() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Strict\DeclareStrictTypesFixer"#,
            r#"{"strategy": "whatever"}"#,
            DECLARE_STRICT_TYPES_ADD_WHEN_MISSING_KEEPS_VALUE_INPUT,
        ),
        r#"<?php
declare(strict_types=0);
echo 1;
"#
    );
}

const HEREDOC_CLOSING_MARKER_CUSTOM_MARKER_INPUT: &str = r#"<?php
$a = <<<EOT
abc
EOT;
$b = <<<'TXT'
abc
TXT;
$c = <<<"sql"
SELECT $x
sql;
$d = <<<Html__
<b>{$y}</b>
  EOD
Html__;
$e = b<<<FOO
  x $z
  FOO;
$f = <<<php_
echo 1;
php_;
"#;

#[test]
fn heredoc_closing_marker_custom_marker() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\HeredocClosingMarkerFixer"#,
            r#"{"closing_marker": "EOF"}"#,
            HEREDOC_CLOSING_MARKER_CUSTOM_MARKER_INPUT,
        ),
        r#"<?php
$a = <<<EOF
abc
EOF;
$b = <<<'EOF'
abc
EOF;
$c = <<<SQL
SELECT $x
SQL;
$d = <<<HTML
<b>{$y}</b>
  EOD
HTML;
$e = b<<<EOF
  x $z
  EOF;
$f = <<<PHP
echo 1;
PHP;
"#
    );
}

#[test]
fn heredoc_closing_marker_empty_marker() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\HeredocClosingMarkerFixer"#,
            r#"{"closing_marker": ""}"#,
            HEREDOC_CLOSING_MARKER_CUSTOM_MARKER_INPUT,
        ),
        r#"<?php
$a = <<<EOD
abc
EOD;
$b = <<<'EOD'
abc
EOD;
$c = <<<SQL
SELECT $x
SQL;
$d = <<<HTML
<b>{$y}</b>
  EOD
HTML;
$e = b<<<EOD
  x $z
  EOD;
$f = <<<PHP
echo 1;
PHP;
"#
    );
}

#[test]
fn heredoc_closing_marker_explicit_heredoc_style() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\HeredocClosingMarkerFixer"#,
            r#"{"explicit_heredoc_style": true}"#,
            HEREDOC_CLOSING_MARKER_CUSTOM_MARKER_INPUT,
        ),
        r#"<?php
$a = <<<"EOD"
abc
EOD;
$b = <<<'EOD'
abc
EOD;
$c = <<<"SQL"
SELECT $x
SQL;
$d = <<<"HTML"
<b>{$y}</b>
  EOD
HTML;
$e = b<<<"EOD"
  x $z
  EOD;
$f = <<<"PHP"
echo 1;
PHP;
"#
    );
}

#[test]
fn heredoc_closing_marker_explicit_heredoc_style_off() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\HeredocClosingMarkerFixer"#,
            r#"{"explicit_heredoc_style": false}"#,
            HEREDOC_CLOSING_MARKER_CUSTOM_MARKER_INPUT,
        ),
        r#"<?php
$a = <<<EOD
abc
EOD;
$b = <<<'EOD'
abc
EOD;
$c = <<<SQL
SELECT $x
SQL;
$d = <<<HTML
<b>{$y}</b>
  EOD
HTML;
$e = b<<<EOD
  x $z
  EOD;
$f = <<<PHP
echo 1;
PHP;
"#
    );
}

#[test]
fn heredoc_closing_marker_reserved_closing_markers() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\HeredocClosingMarkerFixer"#,
            r#"{"reserved_closing_markers": ["Php", "TXT", "foo"]}"#,
            HEREDOC_CLOSING_MARKER_CUSTOM_MARKER_INPUT,
        ),
        r#"<?php
$a = <<<EOD
abc
EOD;
$b = <<<'TXT'
abc
TXT;
$c = <<<EOD
SELECT $x
EOD;
$d = <<<EOD_
<b>{$y}</b>
  EOD
EOD_;
$e = b<<<foo
  x $z
  foo;
$f = <<<Php
echo 1;
Php;
"#
    );
}

#[test]
fn heredoc_closing_marker_no_reserved_closing_markers() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\HeredocClosingMarkerFixer"#,
            r#"{"reserved_closing_markers": []}"#,
            HEREDOC_CLOSING_MARKER_CUSTOM_MARKER_INPUT,
        ),
        r#"<?php
$a = <<<EOD
abc
EOD;
$b = <<<'EOD'
abc
EOD;
$c = <<<EOD
SELECT $x
EOD;
$d = <<<EOD_
<b>{$y}</b>
  EOD
EOD_;
$e = b<<<EOD
  x $z
  EOD;
$f = <<<EOD
echo 1;
EOD;
"#
    );
}

#[test]
fn heredoc_closing_marker_all_options() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\HeredocClosingMarkerFixer"#,
            r#"{"closing_marker": "END", "explicit_heredoc_style": true, "reserved_closing_markers": ["HTML", 1, "html_", "Sql"]}"#,
            HEREDOC_CLOSING_MARKER_CUSTOM_MARKER_INPUT,
        ),
        r#"<?php
$a = <<<"END"
abc
END;
$b = <<<'END'
abc
END;
$c = <<<"Sql"
SELECT $x
Sql;
$d = <<<"html_"
<b>{$y}</b>
  EOD
html_;
$e = b<<<"END"
  x $z
  END;
$f = <<<"END"
echo 1;
END;
"#
    );
}

#[test]
fn heredoc_closing_marker_wrong_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\HeredocClosingMarkerFixer"#,
            r#"{"closing_marker": 5, "explicit_heredoc_style": "yes", "reserved_closing_markers": "SQL"}"#,
            HEREDOC_CLOSING_MARKER_CUSTOM_MARKER_INPUT,
        ),
        r#"<?php
$a = <<<EOD
abc
EOD;
$b = <<<'EOD'
abc
EOD;
$c = <<<SQL
SELECT $x
SQL;
$d = <<<HTML
<b>{$y}</b>
  EOD
HTML;
$e = b<<<EOD
  x $z
  EOD;
$f = <<<PHP
echo 1;
PHP;
"#
    );
}

const HEREDOC_INDENTATION_SAME_AS_START_INPUT: &str = r#"<?php
class A {
    function f() {
        $a = <<<EOD
abc
  def

EOD;
        $b = <<<'EOD'
            abc
              def
            EOD;
        return foo(<<<EOD
        x {$a} y
        z $b
        EOD, 1);
    }
}
$c = <<<EOD
    top
    EOD;
$d = <<<EOD
EOD;
"#;

#[test]
fn heredoc_indentation_same_as_start() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\HeredocIndentationFixer"#,
            r#"{"indentation": "same_as_start"}"#,
            HEREDOC_INDENTATION_SAME_AS_START_INPUT,
        ),
        r#"<?php
class A {
    function f() {
        $a = <<<EOD
        abc
          def

        EOD;
        $b = <<<'EOD'
        abc
          def
        EOD;
        return foo(<<<EOD
        x {$a} y
        z $b
        EOD, 1);
    }
}
$c = <<<EOD
top
EOD;
$d = <<<EOD
EOD;
"#
    );
}

#[test]
fn heredoc_indentation_start_plus_one() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\HeredocIndentationFixer"#,
            r#"{"indentation": "start_plus_one"}"#,
            HEREDOC_INDENTATION_SAME_AS_START_INPUT,
        ),
        r#"<?php
class A {
    function f() {
        $a = <<<EOD
            abc
              def

            EOD;
        $b = <<<'EOD'
            abc
              def
            EOD;
        return foo(<<<EOD
            x {$a} y
            z $b
            EOD, 1);
    }
}
$c = <<<EOD
    top
    EOD;
$d = <<<EOD
    EOD;
"#
    );
}

#[test]
fn heredoc_indentation_unknown_value() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\HeredocIndentationFixer"#,
            r#"{"indentation": "none"}"#,
            HEREDOC_INDENTATION_SAME_AS_START_INPUT,
        ),
        r#"<?php
class A {
    function f() {
        $a = <<<EOD
            abc
              def

            EOD;
        $b = <<<'EOD'
            abc
              def
            EOD;
        return foo(<<<EOD
            x {$a} y
            z $b
            EOD, 1);
    }
}
$c = <<<EOD
    top
    EOD;
$d = <<<EOD
    EOD;
"#
    );
}

#[test]
fn heredoc_indentation_not_a_string() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\HeredocIndentationFixer"#,
            r#"{"indentation": true}"#,
            HEREDOC_INDENTATION_SAME_AS_START_INPUT,
        ),
        r#"<?php
class A {
    function f() {
        $a = <<<EOD
            abc
              def

            EOD;
        $b = <<<'EOD'
            abc
              def
            EOD;
        return foo(<<<EOD
            x {$a} y
            z $b
            EOD, 1);
    }
}
$c = <<<EOD
    top
    EOD;
$d = <<<EOD
    EOD;
"#
    );
}

#[test]
fn heredoc_indentation_same_as_start_tabs() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\HeredocIndentationFixer"#,
            r#"{"indentation": "same_as_start"}"#,
            r#"<?php
if ($a) {
	$b = <<<EOD
			x
				y
			EOD;
}
"#,
        ),
        r#"<?php
if ($a) {
	$b = <<<EOD
	x
		y
	EOD;
}
"#
    );
}

const MULTILINE_WHITESPACE_BEFORE_SEMICOLONS_CHAINED_INPUT: &str = r#"<?php
$this->a()
    ->b()
    ->c();
$x = $y
    ->foo(1, 2)
    ->bar()   ;
$z = Foo::make()
    ->go(); // trailing
function f() {
    return $q
        ->r()
        ;
}
$k = foo()
    ;
$m = $n->o()->p();
if ($a) {
    $b->c(function () {
        return 1;
    })
        ->d();
}
"#;

#[test]
fn multiline_whitespace_before_semicolons_chained() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\MultilineWhitespaceBeforeSemicolonsFixer"#,
            r#"{"strategy": "new_line_for_chained_calls"}"#,
            MULTILINE_WHITESPACE_BEFORE_SEMICOLONS_CHAINED_INPUT,
        ),
        r#"<?php
$this->a()
    ->b()
    ->c()
;
$x = $y
    ->foo(1, 2)
    ->bar()
;
$z = Foo::make()
    ->go() // trailing
;
function f() {
    return $q
        ->r()
    ;
}
$k = foo();
$m = $n->o()->p();
if ($a) {
    $b->c(function () {
        return 1;
    })
        ->d();
}
"#
    );
}

#[test]
fn multiline_whitespace_before_semicolons_chained_nested() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\MultilineWhitespaceBeforeSemicolonsFixer"#,
            r#"{"strategy": "new_line_for_chained_calls"}"#,
            r#"<?php
if ($a) {
    $b->c(function () {
        return 1;
    })
        ->d();
}
"#,
        ),
        r#"<?php
if ($a) {
    $b->c(function () {
        return 1;
    })
        ->d()
    ;
}
"#
    );
}

const MULTILINE_WHITESPACE_BEFORE_SEMICOLONS_CHAINED_MIXED_INPUT: &str = r#"<?php
$a = foo() // c
;
$b = bar() // d
;
$c = 1
;
$d = $e?->f()
  ?->g();
$h = [1,
 2];
$i = A::b()
	::c()
	;
"#;

#[test]
fn multiline_whitespace_before_semicolons_chained_mixed() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\MultilineWhitespaceBeforeSemicolonsFixer"#,
            r#"{"strategy": "new_line_for_chained_calls"}"#,
            MULTILINE_WHITESPACE_BEFORE_SEMICOLONS_CHAINED_MIXED_INPUT,
        ),
        r#"<?php
$a = foo(); // c
$b = bar(); // d
$c = 1;
$d = $e?->f()
  ?->g()
;
$h = [1,
 2];
$i = A::b()
	::c()
	;
"#
    );
}

#[test]
fn multiline_whitespace_before_semicolons_no_multi_line() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\MultilineWhitespaceBeforeSemicolonsFixer"#,
            r#"{"strategy": "no_multi_line"}"#,
            MULTILINE_WHITESPACE_BEFORE_SEMICOLONS_CHAINED_INPUT,
        ),
        r#"<?php
$this->a()
    ->b()
    ->c();
$x = $y
    ->foo(1, 2)
    ->bar()   ;
$z = Foo::make()
    ->go(); // trailing
function f() {
    return $q
        ->r();
}
$k = foo();
$m = $n->o()->p();
if ($a) {
    $b->c(function () {
        return 1;
    })
        ->d();
}
"#
    );
}

#[test]
fn multiline_whitespace_before_semicolons_unknown_strategy() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\MultilineWhitespaceBeforeSemicolonsFixer"#,
            r#"{"strategy": "other"}"#,
            MULTILINE_WHITESPACE_BEFORE_SEMICOLONS_CHAINED_MIXED_INPUT,
        ),
        r#"<?php
$a = foo(); // c
$b = bar(); // d
$c = 1;
$d = $e?->f()
  ?->g();
$h = [1,
 2];
$i = A::b()
	::c()
	;
"#
    );
}

#[test]
fn multiline_whitespace_before_semicolons_strategy_not_a_string() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\MultilineWhitespaceBeforeSemicolonsFixer"#,
            r#"{"strategy": true}"#,
            MULTILINE_WHITESPACE_BEFORE_SEMICOLONS_CHAINED_INPUT,
        ),
        r#"<?php
$this->a()
    ->b()
    ->c();
$x = $y
    ->foo(1, 2)
    ->bar()   ;
$z = Foo::make()
    ->go(); // trailing
function f() {
    return $q
        ->r();
}
$k = foo();
$m = $n->o()->p();
if ($a) {
    $b->c(function () {
        return 1;
    })
        ->d();
}
"#
    );
}

const NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT: &str = r#"<?php

use A\B;

use C\D;


#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );


        return 2;

    }

}
"#;

#[test]
fn no_extra_blank_lines_token_extra() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["extra"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;

#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );

        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_token_throw() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["throw"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;


#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();
        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );


        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_token_return() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["return"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;


#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;
        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );


        return 2;
    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_token_break() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["break"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;


#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;
        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );


        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_token_continue() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["continue"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;


#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;
            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );


        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_token_switch() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["switch"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;


#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {
            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );


        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_token_use() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["use"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;
use C\D;


#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );


        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_token_use_trait() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["use_trait"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;


#[Attr]

class Foo
{

    use T1;
    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );


        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_token_attribute() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["attribute"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;


#[Attr]
class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );


        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_token_curly_brace_block() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["curly_brace_block"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;


#[Attr]

class Foo
{
    use T1;

    use T2;

    public function f($a)
    {
        if ($a) {
            throw new E();
        }
        foreach ($a as $b) {
            if ($b) {
                continue;
            }
            break;
        }
        switch ($a) {
            case 1:
                return 1;
        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );


        return 2;
    }
}
"#
    );
}

#[test]
fn no_extra_blank_lines_token_parenthesis_brace_block() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["parenthesis_brace_block"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;


#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(
            2
        );


        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_token_square_brace_block() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["square_brace_block"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;


#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [
            1,
        ];
        $y = foo(

            2

        );


        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_all_tokens() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["extra", "throw", "return", "break", "continue", "switch", "use", "use_trait", "attribute", "curly_brace_block", "parenthesis_brace_block", "square_brace_block"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;
use C\D;

#[Attr]
class Foo
{
    use T1;
    use T2;

    public function f($a)
    {
        if ($a) {
            throw new E();
        }
        foreach ($a as $b) {
            if ($b) {
                continue;
            }
            break;
        }
        switch ($a) {
            case 1:
                return 1;
        }
        $x = [
            1,
        ];
        $y = foo(
            2
        );

        return 2;
    }
}
"#
    );
}

#[test]
fn no_extra_blank_lines_no_tokens() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": []}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT
    );
}

#[test]
fn no_extra_blank_lines_unknown_token() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["case", "default"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT
    );
}

#[test]
fn no_extra_blank_lines_mixed_list_is_ignored() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["return", 2]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;

#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );

        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_not_a_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": "return"}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;

#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );

        return 2;

    }

}
"#
    );
}

#[test]
fn no_extra_blank_lines_other_key() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"other": ["return"]}"#,
            NO_EXTRA_BLANK_LINES_TOKEN_EXTRA_INPUT,
        ),
        r#"<?php

use A\B;

use C\D;

#[Attr]

class Foo
{

    use T1;

    use T2;

    public function f($a)
    {

        if ($a) {
            throw new E();

        }
        foreach ($a as $b) {
            if ($b) {
                continue;

            }
            break;

        }
        switch ($a) {

            case 1:
                return 1;

        }
        $x = [

            1,

        ];
        $y = foo(

            2

        );

        return 2;

    }

}
"#
    );
}

const NO_SPACES_AROUND_OFFSET_INSIDE_INPUT: &str = r#"<?php
$a = $b [ 0 ] [ 'x' ];
$c = $d
    [ 1 ];
$e = [ 1, 2 ];
$f = foo() [ 2 ];
$g [ ] = 1;
$h{ 1 };
$i[ 
 1
 ];
"#;

#[test]
fn no_spaces_around_offset_inside() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoSpacesAroundOffsetFixer"#,
            r#"{"positions": ["inside"]}"#,
            NO_SPACES_AROUND_OFFSET_INSIDE_INPUT,
        ),
        r#"<?php
$a = $b [0] ['x'];
$c = $d
    [1];
$e = [ 1, 2 ];
$f = foo() [2];
$g [] = 1;
$h{ 1 };
$i[ 
 1
 ];
"#
    );
}

#[test]
fn no_spaces_around_offset_outside() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoSpacesAroundOffsetFixer"#,
            r#"{"positions": ["outside"]}"#,
            NO_SPACES_AROUND_OFFSET_INSIDE_INPUT,
        ),
        r#"<?php
$a = $b[ 0 ][ 'x' ];
$c = $d[ 1 ];
$e = [ 1, 2 ];
$f = foo()[ 2 ];
$g[ ] = 1;
$h{ 1 };
$i[ 
 1
 ];
"#
    );
}

#[test]
fn no_spaces_around_offset_both() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoSpacesAroundOffsetFixer"#,
            r#"{"positions": ["outside", "inside"]}"#,
            NO_SPACES_AROUND_OFFSET_INSIDE_INPUT,
        ),
        r#"<?php
$a = $b[0]['x'];
$c = $d[1];
$e = [ 1, 2 ];
$f = foo()[2];
$g[] = 1;
$h{ 1 };
$i[ 
 1
 ];
"#
    );
}

#[test]
fn no_spaces_around_offset_none() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoSpacesAroundOffsetFixer"#,
            r#"{"positions": []}"#,
            NO_SPACES_AROUND_OFFSET_INSIDE_INPUT,
        ),
        NO_SPACES_AROUND_OFFSET_INSIDE_INPUT
    );
}

#[test]
fn no_spaces_around_offset_unknown_position() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoSpacesAroundOffsetFixer"#,
            r#"{"positions": ["around"]}"#,
            NO_SPACES_AROUND_OFFSET_INSIDE_INPUT,
        ),
        NO_SPACES_AROUND_OFFSET_INSIDE_INPUT
    );
}

#[test]
fn no_spaces_around_offset_mixed_list_is_ignored() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoSpacesAroundOffsetFixer"#,
            r#"{"positions": ["inside", 1]}"#,
            NO_SPACES_AROUND_OFFSET_INSIDE_INPUT,
        ),
        r#"<?php
$a = $b[0]['x'];
$c = $d[1];
$e = [ 1, 2 ];
$f = foo()[2];
$g[] = 1;
$h{ 1 };
$i[ 
 1
 ];
"#
    );
}

#[test]
fn no_spaces_around_offset_not_a_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoSpacesAroundOffsetFixer"#,
            r#"{"positions": "inside"}"#,
            NO_SPACES_AROUND_OFFSET_INSIDE_INPUT,
        ),
        r#"<?php
$a = $b[0]['x'];
$c = $d[1];
$e = [ 1, 2 ];
$f = foo()[2];
$g[] = 1;
$h{ 1 };
$i[ 
 1
 ];
"#
    );
}

const SINGLE_QUOTE_STRINGS_CONTAINING_SINGLE_QUOTE_CHARS_INPUT: &str = r#"<?php
$a = "it's";
$b = "plain";
$c = "say \"hi\" to 'me' for \$5";
$d = "new\nline 'x'";
$e = b"bin'ary";
$f = "a $b 'c'";
$g = "back\\slash'";
$h = "''";
"#;

#[test]
fn single_quote_strings_containing_single_quote_chars() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\SingleQuoteFixer"#,
            r#"{"strings_containing_single_quote_chars": true}"#,
            SINGLE_QUOTE_STRINGS_CONTAINING_SINGLE_QUOTE_CHARS_INPUT,
        ),
        r#"<?php
$a = 'it\'s';
$b = 'plain';
$c = 'say "hi" to \'me\' for $5';
$d = "new\nline 'x'";
$e = b'bin\'ary';
$f = "a $b 'c'";
$g = 'back\\slash\'';
$h = '\'\'';
"#
    );
}

#[test]
fn single_quote_strings_containing_single_quote_chars_off() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\SingleQuoteFixer"#,
            r#"{"strings_containing_single_quote_chars": false}"#,
            SINGLE_QUOTE_STRINGS_CONTAINING_SINGLE_QUOTE_CHARS_INPUT,
        ),
        r#"<?php
$a = "it's";
$b = 'plain';
$c = "say \"hi\" to 'me' for \$5";
$d = "new\nline 'x'";
$e = b"bin'ary";
$f = "a $b 'c'";
$g = "back\\slash'";
$h = "''";
"#
    );
}

#[test]
fn single_quote_option_not_a_bool() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\SingleQuoteFixer"#,
            r#"{"strings_containing_single_quote_chars": 1}"#,
            SINGLE_QUOTE_STRINGS_CONTAINING_SINGLE_QUOTE_CHARS_INPUT,
        ),
        r#"<?php
$a = "it's";
$b = 'plain';
$c = "say \"hi\" to 'me' for \$5";
$d = "new\nline 'x'";
$e = b"bin'ary";
$f = "a $b 'c'";
$g = "back\\slash'";
$h = "''";
"#
    );
}

const SPACE_AFTER_SEMICOLON_REMOVE_IN_EMPTY_FOR_INPUT: &str = r#"<?php
for ($i=0;$i<1; ) {}
for ($i = 0; $i < 1; ) {}
for (;;) {}
for ( ; ; ) {}
for ($i = 1;; ++$i) {}
$a = 1;;
$b = 1;   $c = 2;
$d = 1;	$e = 2;
$f = 1;  // c
$g = 1;	/* c */
if (1) { $h = 1;  }
?>
<?php echo 1;?>
<?php echo 2;"#;

#[test]
fn space_after_semicolon_remove_in_empty_for() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\SpaceAfterSemicolonFixer"#,
            r#"{"remove_in_empty_for_expressions": true}"#,
            SPACE_AFTER_SEMICOLON_REMOVE_IN_EMPTY_FOR_INPUT,
        ),
        r#"<?php
for ($i=0; $i<1; ) {}
for ($i = 0; $i < 1;) {}
for (;;) {}
for ( ;;) {}
for ($i = 1;; ++$i) {}
$a = 1;;
$b = 1; $c = 2;
$d = 1; $e = 2;
$f = 1;  // c
$g = 1;	/* c */
if (1) { $h = 1; }
?>
<?php echo 1; ?>
<?php echo 2;"#
    );
}

const SPACE_AFTER_SEMICOLON_REMOVE_IN_EMPTY_FOR_NESTED_INPUT: &str = r#"<?php
for ($i = 0; ; ++$i) {}
for (;
;
) {}
for ($a = function () { $x = 1;$y = 2; };  ;  ) { for(;  ;) { $z;$w; } }
for /* c */ ($i = 0;   ;) {}
$a=1;$b=2;
"#;

#[test]
fn space_after_semicolon_remove_in_empty_for_nested() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\SpaceAfterSemicolonFixer"#,
            r#"{"remove_in_empty_for_expressions": true}"#,
            SPACE_AFTER_SEMICOLON_REMOVE_IN_EMPTY_FOR_NESTED_INPUT,
        ),
        r#"<?php
for ($i = 0;; ++$i) {}
for (;
;
) {}
for ($a = function () { $x = 1; $y = 2; };;  ) { for(;;) { $z; $w; } }
for /* c */ ($i = 0;;) {}
$a=1; $b=2;
"#
    );
}

#[test]
fn space_after_semicolon_keep_in_empty_for() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\SpaceAfterSemicolonFixer"#,
            r#"{"remove_in_empty_for_expressions": false}"#,
            SPACE_AFTER_SEMICOLON_REMOVE_IN_EMPTY_FOR_INPUT,
        ),
        r#"<?php
for ($i=0; $i<1; ) {}
for ($i = 0; $i < 1; ) {}
for (; ;) {}
for ( ; ; ) {}
for ($i = 1; ; ++$i) {}
$a = 1; ;
$b = 1; $c = 2;
$d = 1; $e = 2;
$f = 1;  // c
$g = 1;	/* c */
if (1) { $h = 1; }
?>
<?php echo 1; ?>
<?php echo 2;"#
    );
}

#[test]
fn space_after_semicolon_keep_in_empty_for_nested() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\SpaceAfterSemicolonFixer"#,
            r#"{"remove_in_empty_for_expressions": false}"#,
            SPACE_AFTER_SEMICOLON_REMOVE_IN_EMPTY_FOR_NESTED_INPUT,
        ),
        r#"<?php
for ($i = 0; ; ++$i) {}
for (;
;
) {}
for ($a = function () { $x = 1; $y = 2; }; ;  ) { for(; ;) { $z; $w; } }
for /* c */ ($i = 0; ;) {}
$a=1; $b=2;
"#
    );
}

#[test]
fn space_after_semicolon_option_not_a_bool() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\SpaceAfterSemicolonFixer"#,
            r#"{"remove_in_empty_for_expressions": "yes"}"#,
            SPACE_AFTER_SEMICOLON_REMOVE_IN_EMPTY_FOR_INPUT,
        ),
        r#"<?php
for ($i=0; $i<1; ) {}
for ($i = 0; $i < 1; ) {}
for (; ;) {}
for ( ; ; ) {}
for ($i = 1; ; ++$i) {}
$a = 1; ;
$b = 1; $c = 2;
$d = 1; $e = 2;
$f = 1;  // c
$g = 1;	/* c */
if (1) { $h = 1; }
?>
<?php echo 1; ?>
<?php echo 2;"#
    );
}

#[test]
fn space_after_semicolon_for_at_end() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Semicolon\SpaceAfterSemicolonFixer"#,
            r#"{"remove_in_empty_for_expressions": true}"#,
            r#"<?php $a=1;$b=2; for"#,
        ),
        r#"<?php $a=1; $b=2; for"#
    );
}

const STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT: &str = r#"<?php
$a = 'a\b \\c \' \\\d \\\\e';
$b = "a\b \\c \n \" \\\d \\\\e \$ \x4 \xZ \u{1} \u1 \\{$a} \q";
$c = "x\y $a z\\w {$a}\k\\";
$d = <<<EOD
h\i \\j \n \" \\\k $a l\m \\\\n
EOD;
$e = <<<'EOD'
n\o \\p
EOD;
$f = `ls \a \\b $a \c`;
$g = b"q\r \\s \z";
"#;

#[test]
fn string_implicit_backslashes_single_quoted_escape() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"#,
            r#"{"single_quoted": "escape"}"#,
            STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT,
        ),
        r#"<?php
$a = 'a\\b \\c \' \\\\d \\\\e';
$b = "a\\b \\c \n \" \\\\d \\\\e \$ \x4 \\xZ \u{1} \\u1 \\{$a} \\q";
$c = "x\\y $a z\\w {$a}\\k\\";
$d = <<<EOD
h\\i \\j \n \\" \\\\k $a l\\m \\\\n
EOD;
$e = <<<'EOD'
n\o \\p
EOD;
$f = `ls \\a \\b $a \\c`;
$g = b"q\r \\s \\z";
"#
    );
}

#[test]
fn string_implicit_backslashes_single_quoted_ignore() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"#,
            r#"{"single_quoted": "ignore"}"#,
            STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT,
        ),
        r#"<?php
$a = 'a\b \\c \' \\\d \\\\e';
$b = "a\\b \\c \n \" \\\\d \\\\e \$ \x4 \\xZ \u{1} \\u1 \\{$a} \\q";
$c = "x\\y $a z\\w {$a}\\k\\";
$d = <<<EOD
h\\i \\j \n \\" \\\\k $a l\\m \\\\n
EOD;
$e = <<<'EOD'
n\o \\p
EOD;
$f = `ls \\a \\b $a \\c`;
$g = b"q\r \\s \\z";
"#
    );
}

#[test]
fn string_implicit_backslashes_single_quoted_unescape() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"#,
            r#"{"single_quoted": "unescape"}"#,
            STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT,
        ),
        r#"<?php
$a = 'a\b \c \' \\\d \\\e';
$b = "a\\b \\c \n \" \\\\d \\\\e \$ \x4 \\xZ \u{1} \\u1 \\{$a} \\q";
$c = "x\\y $a z\\w {$a}\\k\\";
$d = <<<EOD
h\\i \\j \n \\" \\\\k $a l\\m \\\\n
EOD;
$e = <<<'EOD'
n\o \\p
EOD;
$f = `ls \\a \\b $a \\c`;
$g = b"q\r \\s \\z";
"#
    );
}

#[test]
fn string_implicit_backslashes_double_quoted_unescape() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"#,
            r#"{"double_quoted": "unescape"}"#,
            STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT,
        ),
        r#"<?php
$a = 'a\b \c \' \\\d \\\e';
$b = "a\b \c \n \" \\\d \\\\e \$ \x4 \xZ \u{1} \u1 \\{$a} \q";
$c = "x\y $a z\w {$a}\k\\";
$d = <<<EOD
h\\i \\j \n \\" \\\\k $a l\\m \\\\n
EOD;
$e = <<<'EOD'
n\o \\p
EOD;
$f = `ls \\a \\b $a \\c`;
$g = b"q\r \s \z";
"#
    );
}

#[test]
fn string_implicit_backslashes_double_quoted_ignore() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"#,
            r#"{"double_quoted": "ignore"}"#,
            STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT,
        ),
        r#"<?php
$a = 'a\b \c \' \\\d \\\e';
$b = "a\b \\c \n \" \\\d \\\\e \$ \x4 \xZ \u{1} \u1 \\{$a} \q";
$c = "x\y $a z\\w {$a}\k\\";
$d = <<<EOD
h\\i \\j \n \\" \\\\k $a l\\m \\\\n
EOD;
$e = <<<'EOD'
n\o \\p
EOD;
$f = `ls \\a \\b $a \\c`;
$g = b"q\r \\s \z";
"#
    );
}

#[test]
fn string_implicit_backslashes_double_quoted_escape() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"#,
            r#"{"double_quoted": "escape"}"#,
            STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT,
        ),
        r#"<?php
$a = 'a\b \c \' \\\d \\\e';
$b = "a\\b \\c \n \" \\\\d \\\\e \$ \x4 \\xZ \u{1} \\u1 \\{$a} \\q";
$c = "x\\y $a z\\w {$a}\\k\\";
$d = <<<EOD
h\\i \\j \n \\" \\\\k $a l\\m \\\\n
EOD;
$e = <<<'EOD'
n\o \\p
EOD;
$f = `ls \\a \\b $a \\c`;
$g = b"q\r \\s \\z";
"#
    );
}

#[test]
fn string_implicit_backslashes_heredoc_unescape() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"#,
            r#"{"heredoc": "unescape"}"#,
            STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT,
        ),
        r#"<?php
$a = 'a\b \c \' \\\d \\\e';
$b = "a\\b \\c \n \" \\\\d \\\\e \$ \x4 \\xZ \u{1} \\u1 \\{$a} \\q";
$c = "x\\y $a z\\w {$a}\\k\\";
$d = <<<EOD
h\i \j \n \" \\\k $a l\m \\\\n
EOD;
$e = <<<'EOD'
n\o \\p
EOD;
$f = `ls \a \b $a \c`;
$g = b"q\r \\s \\z";
"#
    );
}

#[test]
fn string_implicit_backslashes_heredoc_ignore() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"#,
            r#"{"heredoc": "ignore"}"#,
            STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT,
        ),
        r#"<?php
$a = 'a\b \c \' \\\d \\\e';
$b = "a\\b \\c \n \" \\\\d \\\\e \$ \x4 \\xZ \u{1} \\u1 \\{$a} \\q";
$c = "x\\y $a z\\w {$a}\\k\\";
$d = <<<EOD
h\i \\j \n \" \\\k $a l\m \\\\n
EOD;
$e = <<<'EOD'
n\o \\p
EOD;
$f = `ls \a \\b $a \c`;
$g = b"q\r \\s \\z";
"#
    );
}

#[test]
fn string_implicit_backslashes_all_reversed() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"#,
            r#"{"single_quoted": "escape", "double_quoted": "unescape", "heredoc": "unescape"}"#,
            STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT,
        ),
        r#"<?php
$a = 'a\\b \\c \' \\\\d \\\\e';
$b = "a\b \c \n \" \\\d \\\\e \$ \x4 \xZ \u{1} \u1 \\{$a} \q";
$c = "x\y $a z\w {$a}\k\\";
$d = <<<EOD
h\i \j \n \" \\\k $a l\m \\\\n
EOD;
$e = <<<'EOD'
n\o \\p
EOD;
$f = `ls \a \b $a \c`;
$g = b"q\r \s \z";
"#
    );
}

#[test]
fn string_implicit_backslashes_all_ignore() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"#,
            r#"{"single_quoted": "ignore", "double_quoted": "ignore", "heredoc": "ignore"}"#,
            STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT,
        ),
        STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT
    );
}

#[test]
fn string_implicit_backslashes_unknown_and_empty_values() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\StringNotation\StringImplicitBackslashesFixer"#,
            r#"{"single_quoted": "", "double_quoted": "other", "heredoc": 7}"#,
            STRING_IMPLICIT_BACKSLASHES_SINGLE_QUOTED_ESCAPE_INPUT,
        ),
        r#"<?php
$a = 'a\b \c \' \\\d \\\e';
$b = "a\b \c \n \" \\\d \\\\e \$ \x4 \xZ \u{1} \u1 \\{$a} \q";
$c = "x\y $a z\w {$a}\k\\";
$d = <<<EOD
h\\i \\j \n \\" \\\\k $a l\\m \\\\n
EOD;
$e = <<<'EOD'
n\o \\p
EOD;
$f = `ls \\a \\b $a \\c`;
$g = b"q\r \s \z";
"#
    );
}

const CLASS_CONSTANT_VISIBILITY_FIXABLE_INPUT: &str = r#"<?php
const GLOBAL_ONE = 1;
use const A\B;
class Foo
{
    const A = 1;
    public const B = 2;
    protected const C = 3;
    private const D = 4;
    final const E = 5;
    final public const F = 6;
    /** doc */
    const G = 7, H = 8;
    #[Attr]
    const I = 9;
    const int J = 10;
    FINAL CONST K = 1;
    function m() { $x = new class { const L = 1; }; return static::A; }
}
interface Bar { const M = 1; }
trait Baz { const N = 1; }
enum Qux { const O = 1; case P; }
abstract class Z { // c
    const Q = 1;const R = 2;
}
"#;

#[test]
fn class_constant_visibility_fixable() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassConstantVisibilitySniff"#,
            r#"{"fixable": true}"#,
            CLASS_CONSTANT_VISIBILITY_FIXABLE_INPUT,
        ),
        r#"<?php
const GLOBAL_ONE = 1;
use const A\B;
class Foo
{
    public const A = 1;
    public const B = 2;
    protected const C = 3;
    private const D = 4;
    final public const E = 5;
    final public const F = 6;
    /** doc */
    public const G = 7, H = 8;
    #[Attr]
    public const I = 9;
    public const int J = 10;
    FINAL public CONST K = 1;
    function m() { $x = new class { public const L = 1; }; return static::A; }
}
interface Bar { public const M = 1; }
trait Baz { public const N = 1; }
enum Qux { public const O = 1; case P; }
abstract class Z { // c
    public const Q = 1;public const R = 2;
}
"#
    );
}

#[test]
fn class_constant_visibility_not_fixable() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassConstantVisibilitySniff"#,
            r#"{"fixable": false}"#,
            CLASS_CONSTANT_VISIBILITY_FIXABLE_INPUT,
        ),
        CLASS_CONSTANT_VISIBILITY_FIXABLE_INPUT
    );
}

#[test]
fn class_constant_visibility_fixable_not_a_bool() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassConstantVisibilitySniff"#,
            r#"{"fixable": 1}"#,
            CLASS_CONSTANT_VISIBILITY_FIXABLE_INPUT,
        ),
        CLASS_CONSTANT_VISIBILITY_FIXABLE_INPUT
    );
}

#[test]
fn class_constant_visibility_fixable_string() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassConstantVisibilitySniff"#,
            r#"{"fixable": "true"}"#,
            CLASS_CONSTANT_VISIBILITY_FIXABLE_INPUT,
        ),
        CLASS_CONSTANT_VISIBILITY_FIXABLE_INPUT
    );
}

const SINGLE_LINE_ARRAY_WHITESPACE_ONE_SPACE_INPUT: &str = r#"<?php
$a = [1,2 , 3];
$a = [ ];
$a = [];
$a = [  1  ];
$a = [[1], [ 2 ]];
$a = array(1, [2]);
$a = array( );
$a = array(   1,2   );
$a = [1, 2, ];
$a = [	1	];
$a = [/* c */ 1 /* d */];
$a = [
  1, [2], [ ]];
[$a, , $b] = $x; [ ,] = $y;
$q = [1,2 ]; $r = [ 'a' => [ ], 'b' => "x{$y[ 1 ]}" ]; foo([1,2],[3]);
$s = $t[ 1 ] + $u[2]; $v = [ $t[ 1 ],  fn($a,$b) => [$a,$b]];
"#;

#[test]
fn single_line_array_whitespace_one_space() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff"#,
            r#"{"spacesAroundBrackets": 1}"#,
            SINGLE_LINE_ARRAY_WHITESPACE_ONE_SPACE_INPUT,
        ),
        r#"<?php
$a = [ 1, 2, 3 ];
$a = [ ];
$a = [];
$a = [ 1 ];
$a = [ [ 1 ], [ 2 ] ];
$a = array( 1, [ 2 ] );
$a = array( );
$a = array( 1, 2 );
$a = [ 1, 2, ];
$a = [ 1 ];
$a = [ /* c */ 1 /* d */ ];
$a = [
  1, [2], [ ]];
[ $a, , $b ] = $x; [ , ] = $y;
$q = [ 1, 2 ]; $r = [ 'a' => [ ], 'b' => "x{$y[ 1 ]}" ]; foo([ 1, 2 ],[ 3 ]);
$s = $t[ 1 ] + $u[2]; $v = [ $t[ 1 ], fn($a,$b) => [ $a, $b ] ];
"#
    );
}

#[test]
fn single_line_array_whitespace_two_spaces_empty_check() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff"#,
            r#"{"spacesAroundBrackets": 2, "enableEmptyArrayCheck": true}"#,
            SINGLE_LINE_ARRAY_WHITESPACE_ONE_SPACE_INPUT,
        ),
        r#"<?php
$a = [  1, 2, 3  ];
$a = [];
$a = [];
$a = [  1  ];
$a = [  [  1  ], [  2  ]  ];
$a = array(  1, [  2  ]  );
$a = array();
$a = array(  1, 2  );
$a = [  1, 2,  ];
$a = [	1  ];
$a = [  /* c */ 1 /* d */  ];
$a = [
  1, [2], [ ]];
[  $a, , $b  ] = $x; [  ,  ] = $y;
$q = [  1, 2  ]; $r = [  'a' => [], 'b' => "x{$y[ 1 ]}"  ]; foo([  1, 2  ],[  3  ]);
$s = $t[ 1 ] + $u[2]; $v = [  $t[ 1 ], fn($a,$b) => [  $a, $b  ]  ];
"#
    );
}

#[test]
fn single_line_array_whitespace_empty_check() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff"#,
            r#"{"enableEmptyArrayCheck": true}"#,
            SINGLE_LINE_ARRAY_WHITESPACE_ONE_SPACE_INPUT,
        ),
        r#"<?php
$a = [1, 2, 3];
$a = [];
$a = [];
$a = [1];
$a = [[1], [2]];
$a = array(1, [2]);
$a = array();
$a = array(1, 2);
$a = [1, 2,];
$a = [1];
$a = [/* c */ 1 /* d */];
$a = [
  1, [2], [ ]];
[$a, , $b] = $x; [,] = $y;
$q = [1, 2]; $r = ['a' => [], 'b' => "x{$y[ 1 ]}"]; foo([1, 2],[3]);
$s = $t[ 1 ] + $u[2]; $v = [$t[ 1 ], fn($a,$b) => [$a, $b]];
"#
    );
}

#[test]
fn single_line_array_whitespace_no_empty_check() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff"#,
            r#"{"enableEmptyArrayCheck": false, "spacesAroundBrackets": 0}"#,
            SINGLE_LINE_ARRAY_WHITESPACE_ONE_SPACE_INPUT,
        ),
        r#"<?php
$a = [1, 2, 3];
$a = [ ];
$a = [];
$a = [1];
$a = [[1], [2]];
$a = array(1, [2]);
$a = array( );
$a = array(1, 2);
$a = [1, 2,];
$a = [1];
$a = [/* c */ 1 /* d */];
$a = [
  1, [2], [ ]];
[$a, , $b] = $x; [,] = $y;
$q = [1, 2]; $r = ['a' => [ ], 'b' => "x{$y[ 1 ]}"]; foo([1, 2],[3]);
$s = $t[ 1 ] + $u[2]; $v = [$t[ 1 ], fn($a,$b) => [$a, $b]];
"#
    );
}

#[test]
fn single_line_array_whitespace_float_spaces() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff"#,
            r#"{"spacesAroundBrackets": 1.9}"#,
            SINGLE_LINE_ARRAY_WHITESPACE_ONE_SPACE_INPUT,
        ),
        r#"<?php
$a = [ 1, 2, 3 ];
$a = [ ];
$a = [];
$a = [ 1 ];
$a = [ [ 1 ], [ 2 ] ];
$a = array( 1, [ 2 ] );
$a = array( );
$a = array( 1, 2 );
$a = [ 1, 2, ];
$a = [ 1 ];
$a = [ /* c */ 1 /* d */ ];
$a = [
  1, [2], [ ]];
[ $a, , $b ] = $x; [ , ] = $y;
$q = [ 1, 2 ]; $r = [ 'a' => [ ], 'b' => "x{$y[ 1 ]}" ]; foo([ 1, 2 ],[ 3 ]);
$s = $t[ 1 ] + $u[2]; $v = [ $t[ 1 ], fn($a,$b) => [ $a, $b ] ];
"#
    );
}

#[test]
fn single_line_array_whitespace_string_spaces() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff"#,
            r#"{"spacesAroundBrackets": "1", "enableEmptyArrayCheck": "1"}"#,
            SINGLE_LINE_ARRAY_WHITESPACE_ONE_SPACE_INPUT,
        ),
        r#"<?php
$a = [1, 2, 3];
$a = [ ];
$a = [];
$a = [1];
$a = [[1], [2]];
$a = array(1, [2]);
$a = array( );
$a = array(1, 2);
$a = [1, 2,];
$a = [1];
$a = [/* c */ 1 /* d */];
$a = [
  1, [2], [ ]];
[$a, , $b] = $x; [,] = $y;
$q = [1, 2]; $r = ['a' => [ ], 'b' => "x{$y[ 1 ]}"]; foo([1, 2],[3]);
$s = $t[ 1 ] + $u[2]; $v = [$t[ 1 ], fn($a,$b) => [$a, $b]];
"#
    );
}

#[test]
fn single_line_array_whitespace_never_settles() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff"#,
            r#"{"spacesAroundBrackets": 1}"#,
            r#"<?php
$q = [1,2];
[, $b] = $x;
"#,
        ),
        r#"<?php
$q = [1,2];
[, $b] = $x;
"#
    );
}

const SINGLE_LINE_ARRAY_WHITESPACE_NEVER_SETTLES_SPACED_INPUT: &str = r#"<?php
$q = [1,2];
[ , $b] = $x;
"#;

#[test]
fn single_line_array_whitespace_never_settles_spaced() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff"#,
            r#"{"spacesAroundBrackets": 3}"#,
            SINGLE_LINE_ARRAY_WHITESPACE_NEVER_SETTLES_SPACED_INPUT,
        ),
        SINGLE_LINE_ARRAY_WHITESPACE_NEVER_SETTLES_SPACED_INPUT
    );
}

#[test]
fn single_line_array_whitespace_skipped_item_default() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\SingleLineArrayWhitespaceSniff"#,
            r#"{"enableEmptyArrayCheck": true}"#,
            SINGLE_LINE_ARRAY_WHITESPACE_NEVER_SETTLES_SPACED_INPUT,
        ),
        r#"<?php
$q = [1, 2];
[, $b] = $x;
"#
    );
}

const TRAILING_ARRAY_COMMA_NOT_AFTER_HEREDOC_INPUT: &str = r#"<?php
$a = [
    1,
    2
];
$b = [
    <<<EOT
    text
    EOT
];
$c = array(
    'x' => <<<'NOW'
text
NOW
);
$d = [
    <<<EOT
    a $x b
    EOT . 'x'
];
$e = [
    foo(<<<EOT
    a
    EOT)
];
$f = [
    <<<EOT
    a {$x}
    EOT // c
];
$g = [
    b<<<"EOT"
    a {$x}
    EOT
];
$h = [1, <<<EOT
    a
    EOT
];
"#;

#[test]
fn trailing_array_comma_not_after_heredoc() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\TrailingArrayCommaSniff"#,
            r#"{"enableAfterHeredoc": false}"#,
            TRAILING_ARRAY_COMMA_NOT_AFTER_HEREDOC_INPUT,
        ),
        r#"<?php
$a = [
    1,
    2,
];
$b = [
    <<<EOT
    text
    EOT
];
$c = array(
    'x' => <<<'NOW'
text
NOW
);
$d = [
    <<<EOT
    a $x b
    EOT . 'x',
];
$e = [
    foo(<<<EOT
    a
    EOT),
];
$f = [
    <<<EOT
    a {$x}
    EOT // c
];
$g = [
    b<<<"EOT"
    a {$x}
    EOT
];
$h = [1, <<<EOT
    a
    EOT
];
"#
    );
}

#[test]
fn trailing_array_comma_after_heredoc() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\TrailingArrayCommaSniff"#,
            r#"{"enableAfterHeredoc": true}"#,
            TRAILING_ARRAY_COMMA_NOT_AFTER_HEREDOC_INPUT,
        ),
        r#"<?php
$a = [
    1,
    2,
];
$b = [
    <<<EOT
    text
    EOT,
];
$c = array(
    'x' => <<<'NOW'
text
NOW,
);
$d = [
    <<<EOT
    a $x b
    EOT . 'x',
];
$e = [
    foo(<<<EOT
    a
    EOT),
];
$f = [
    <<<EOT
    a {$x}
    EOT, // c
];
$g = [
    b<<<"EOT"
    a {$x}
    EOT,
];
$h = [1, <<<EOT
    a
    EOT,
];
"#
    );
}

#[test]
fn trailing_array_comma_after_heredoc_null() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\TrailingArrayCommaSniff"#,
            r#"{"enableAfterHeredoc": null}"#,
            TRAILING_ARRAY_COMMA_NOT_AFTER_HEREDOC_INPUT,
        ),
        r#"<?php
$a = [
    1,
    2,
];
$b = [
    <<<EOT
    text
    EOT,
];
$c = array(
    'x' => <<<'NOW'
text
NOW,
);
$d = [
    <<<EOT
    a $x b
    EOT . 'x',
];
$e = [
    foo(<<<EOT
    a
    EOT),
];
$f = [
    <<<EOT
    a {$x}
    EOT, // c
];
$g = [
    b<<<"EOT"
    a {$x}
    EOT,
];
$h = [1, <<<EOT
    a
    EOT,
];
"#
    );
}

#[test]
fn trailing_array_comma_after_heredoc_not_a_bool() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Arrays\TrailingArrayCommaSniff"#,
            r#"{"enableAfterHeredoc": 0}"#,
            TRAILING_ARRAY_COMMA_NOT_AFTER_HEREDOC_INPUT,
        ),
        r#"<?php
$a = [
    1,
    2,
];
$b = [
    <<<EOT
    text
    EOT,
];
$c = array(
    'x' => <<<'NOW'
text
NOW,
);
$d = [
    <<<EOT
    a $x b
    EOT . 'x',
];
$e = [
    foo(<<<EOT
    a
    EOT),
];
$f = [
    <<<EOT
    a {$x}
    EOT, // c
];
$g = [
    b<<<"EOT"
    a {$x}
    EOT,
];
$h = [1, <<<EOT
    a
    EOT,
];
"#
    );
}

const ATTRIBUTE_AND_TARGET_SPACING_ONE_LINE_INPUT: &str = r#"<?php
#[A] class S {}
#[B]
class T {}
#[C]

class U {}
#[D]


    class V {}
class W {
    #[E] public $a;
    #[F]
    public $b;
    #[G]

    #[H] public function m(#[I] $p, #[J]
        $q) {}
	#[N]	public $f;
    #[O]


    public $g;
    #[Q] #[R]
    /** doc */
    public $h;
    #[S]
    #[T] /** doc */ public $i;
}
$f = #[P] fn () => 1;
"#;

#[test]
fn attribute_and_target_spacing_one_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Attributes\AttributeAndTargetSpacingSniff"#,
            r#"{"linesCount": 1}"#,
            ATTRIBUTE_AND_TARGET_SPACING_ONE_LINE_INPUT,
        ),
        r#"<?php
#[A]

class S {}
#[B]

class T {}
#[C]

class U {}
#[D]

    class V {}
class W {
    #[E]

	public $a;
    #[F]

    public $b;
    #[G]

    #[H]

	public function m(#[I]

	$p, #[J]

        $q) {}
	#[N]

	public $f;
    #[O]

    public $g;
    #[Q] #[R]

    /** doc */
    public $h;
    #[S]
    #[T]

	/** doc */ public $i;
}
$f = #[P]

fn () => 1;
"#
    );
}

#[test]
fn attribute_and_target_spacing_two_lines_same_line_allowed() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Attributes\AttributeAndTargetSpacingSniff"#,
            r#"{"linesCount": 2, "allowOnSameLine": true}"#,
            ATTRIBUTE_AND_TARGET_SPACING_ONE_LINE_INPUT,
        ),
        r#"<?php
#[A] class S {}
#[B]


class T {}
#[C]


class U {}
#[D]


    class V {}
class W {
    #[E] public $a;
    #[F]


    public $b;
    #[G]

    #[H] public function m(#[I] $p, #[J]


        $q) {}
	#[N]	public $f;
    #[O]


    public $g;
    #[Q] #[R]


    /** doc */
    public $h;
    #[S]
    #[T] /** doc */ public $i;
}
$f = #[P] fn () => 1;
"#
    );
}

#[test]
fn attribute_and_target_spacing_same_line_allowed() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Attributes\AttributeAndTargetSpacingSniff"#,
            r#"{"allowOnSameLine": true}"#,
            ATTRIBUTE_AND_TARGET_SPACING_ONE_LINE_INPUT,
        ),
        r#"<?php
#[A] class S {}
#[B]
class T {}
#[C]
class U {}
#[D]
    class V {}
class W {
    #[E] public $a;
    #[F]
    public $b;
    #[G]

    #[H] public function m(#[I] $p, #[J]
        $q) {}
	#[N]	public $f;
    #[O]
    public $g;
    #[Q] #[R]
    /** doc */
    public $h;
    #[S]
    #[T] /** doc */ public $i;
}
$f = #[P] fn () => 1;
"#
    );
}

#[test]
fn attribute_and_target_spacing_same_line_not_allowed() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Attributes\AttributeAndTargetSpacingSniff"#,
            r#"{"allowOnSameLine": false, "linesCount": 0}"#,
            ATTRIBUTE_AND_TARGET_SPACING_ONE_LINE_INPUT,
        ),
        r#"<?php
#[A]
class S {}
#[B]
class T {}
#[C]
class U {}
#[D]
    class V {}
class W {
    #[E]
	public $a;
    #[F]
    public $b;
    #[G]

    #[H]
	public function m(#[I]
	$p, #[J]
        $q) {}
	#[N]
	public $f;
    #[O]
    public $g;
    #[Q] #[R]
    /** doc */
    public $h;
    #[S]
    #[T]
	/** doc */ public $i;
}
$f = #[P]
fn () => 1;
"#
    );
}

#[test]
fn attribute_and_target_spacing_odd_values() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Attributes\AttributeAndTargetSpacingSniff"#,
            r#"{"allowOnSameLine": "yes", "linesCount": "2"}"#,
            ATTRIBUTE_AND_TARGET_SPACING_ONE_LINE_INPUT,
        ),
        r#"<?php
#[A]
class S {}
#[B]
class T {}
#[C]
class U {}
#[D]
    class V {}
class W {
    #[E]
	public $a;
    #[F]
    public $b;
    #[G]

    #[H]
	public function m(#[I]
	$p, #[J]
        $q) {}
	#[N]
	public $f;
    #[O]
    public $g;
    #[Q] #[R]
    /** doc */
    public $h;
    #[S]
    #[T]
	/** doc */ public $i;
}
$f = #[P]
fn () => 1;
"#
    );
}

#[test]
fn attribute_and_target_spacing_float_lines() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Attributes\AttributeAndTargetSpacingSniff"#,
            r#"{"linesCount": 1.5}"#,
            ATTRIBUTE_AND_TARGET_SPACING_ONE_LINE_INPUT,
        ),
        r#"<?php
#[A]

class S {}
#[B]

class T {}
#[C]

class U {}
#[D]

    class V {}
class W {
    #[E]

	public $a;
    #[F]

    public $b;
    #[G]

    #[H]

	public function m(#[I]

	$p, #[J]

        $q) {}
	#[N]

	public $f;
    #[O]

    public $g;
    #[Q] #[R]

    /** doc */
    public $h;
    #[S]
    #[T]

	/** doc */ public $i;
}
$f = #[P]

fn () => 1;
"#
    );
}

const BACKED_ENUM_TYPE_SPACING_BEFORE_TYPE_ONE_INPUT: &str = r#"<?php
enum A: string {}
enum B :string {}
enum C   :   int {}
enum D:int {}
enum E	:	string implements I {}
enum G
    :
    string {}
enum H { case X; }
enum K :  \Foo {}
class L { function m(): int { return $a ? 1 : 2; } }
"#;

#[test]
fn backed_enum_type_spacing_before_type_one() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\BackedEnumTypeSpacingSniff"#,
            r#"{"spacesCountBeforeType": 1}"#,
            BACKED_ENUM_TYPE_SPACING_BEFORE_TYPE_ONE_INPUT,
        ),
        r#"<?php
enum A: string {}
enum B: string {}
enum C: int {}
enum D: int {}
enum E: string implements I {}
enum G: string {}
enum H { case X; }
enum K: \Foo {}
class L { function m(): int { return $a ? 1 : 2; } }
"#
    );
}

#[test]
fn backed_enum_type_spacing_colon_one_type_none() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\BackedEnumTypeSpacingSniff"#,
            r#"{"spacesCountBeforeColon": 1, "spacesCountBeforeType": 0}"#,
            BACKED_ENUM_TYPE_SPACING_BEFORE_TYPE_ONE_INPUT,
        ),
        r#"<?php
enum A :string {}
enum B :string {}
enum C :int {}
enum D :int {}
enum E :string implements I {}
enum G :string {}
enum H { case X; }
enum K :\Foo {}
class L { function m(): int { return $a ? 1 : 2; } }
"#
    );
}

#[test]
fn backed_enum_type_spacing_colon_two_type_three() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\BackedEnumTypeSpacingSniff"#,
            r#"{"spacesCountBeforeColon": 2, "spacesCountBeforeType": 3}"#,
            BACKED_ENUM_TYPE_SPACING_BEFORE_TYPE_ONE_INPUT,
        ),
        r#"<?php
enum A  :   string {}
enum B  :   string {}
enum C  :   int {}
enum D  :   int {}
enum E	:	string implements I {}
enum G  :   string {}
enum H { case X; }
enum K  :   \Foo {}
class L { function m(): int { return $a ? 1 : 2; } }
"#
    );
}

#[test]
fn backed_enum_type_spacing_colon_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\BackedEnumTypeSpacingSniff"#,
            r#"{"spacesCountBeforeColon": 1}"#,
            BACKED_ENUM_TYPE_SPACING_BEFORE_TYPE_ONE_INPUT,
        ),
        r#"<?php
enum A : string {}
enum B : string {}
enum C : int {}
enum D : int {}
enum E : string implements I {}
enum G : string {}
enum H { case X; }
enum K : \Foo {}
class L { function m(): int { return $a ? 1 : 2; } }
"#
    );
}

#[test]
fn backed_enum_type_spacing_float() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\BackedEnumTypeSpacingSniff"#,
            r#"{"spacesCountBeforeColon": 1.2, "spacesCountBeforeType": 2.9}"#,
            BACKED_ENUM_TYPE_SPACING_BEFORE_TYPE_ONE_INPUT,
        ),
        r#"<?php
enum A :  string {}
enum B :  string {}
enum C :  int {}
enum D :  int {}
enum E :  string implements I {}
enum G :  string {}
enum H { case X; }
enum K :  \Foo {}
class L { function m(): int { return $a ? 1 : 2; } }
"#
    );
}

#[test]
fn backed_enum_type_spacing_strings() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\BackedEnumTypeSpacingSniff"#,
            r#"{"spacesCountBeforeColon": "1", "spacesCountBeforeType": "2"}"#,
            BACKED_ENUM_TYPE_SPACING_BEFORE_TYPE_ONE_INPUT,
        ),
        r#"<?php
enum A: string {}
enum B: string {}
enum C: int {}
enum D: int {}
enum E: string implements I {}
enum G: string {}
enum H { case X; }
enum K: \Foo {}
class L { function m(): int { return $a ? 1 : 2; } }
"#
    );
}

const SPACES_INSIDE_PARENTHESES_SINGLE_INPUT: &str = r#"<?php
if ($a) { foo( $b ); }
function bar(  $x,$y  ) {}
$a = (int) $b; $c = ( string )$d; $e = (  $f  );
foo(); foo( ); foo(
    $a,
    $b
);
$g = array( 1, 2 ); $h = array(1,2);
foo( /* c */ $a /* d */ );
foo(/* c */ $a /* d */);
foo(	$tab	);
$x = fn( $a ) => ( $a );
new Foo(...$a); isset($a[0]); list($q, $w) = $z;
foo( $a, );
match($a) { 1 => (2), };
$y = $o->m( (int)$a );
$y = ((($a)));
foo($a) (int) $b;
"#;

#[test]
fn spaces_inside_parentheses_single() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\SpacesInsideParenthesesFixer"#,
            r#"{"space": "single"}"#,
            SPACES_INSIDE_PARENTHESES_SINGLE_INPUT,
        ),
        r#"<?php
if ( $a ) { foo( $b ); }
function bar( $x,$y ) {}
$a = (int) $b; $c = ( string )$d; $e = ( $f );
foo(); foo(); foo(
    $a,
    $b
);
$g = array( 1, 2 ); $h = array( 1,2 );
foo( /* c */ $a /* d */ );
foo( /* c */ $a /* d */ );
foo( $tab );
$x = fn( $a ) => ( $a );
new Foo( ...$a ); isset( $a[0] ); list( $q, $w ) = $z;
foo( $a, );
match( $a ) { 1 => ( 2 ), };
$y = $o->m( (int)$a );
$y = ( ( ( $a ) ) );
foo( $a ) ( int ) $b;
"#
    );
}

#[test]
fn spaces_inside_parentheses_none() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\SpacesInsideParenthesesFixer"#,
            r#"{"space": "none"}"#,
            SPACES_INSIDE_PARENTHESES_SINGLE_INPUT,
        ),
        r#"<?php
if ($a) { foo($b); }
function bar($x,$y) {}
$a = (int) $b; $c = ( string )$d; $e = ($f);
foo(); foo(); foo(
    $a,
    $b
);
$g = array( 1, 2 ); $h = array(1,2);
foo( /* c */ $a /* d */);
foo(/* c */ $a /* d */);
foo($tab);
$x = fn($a) => ($a);
new Foo(...$a); isset($a[0]); list($q, $w) = $z;
foo($a, );
match($a) { 1 => (2), };
$y = $o->m((int)$a);
$y = ((($a)));
foo($a) (int) $b;
"#
    );
}

#[test]
fn spaces_inside_parentheses_unknown_value() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\SpacesInsideParenthesesFixer"#,
            r#"{"space": "other"}"#,
            SPACES_INSIDE_PARENTHESES_SINGLE_INPUT,
        ),
        r#"<?php
if ($a) { foo($b); }
function bar($x,$y) {}
$a = (int) $b; $c = ( string )$d; $e = ($f);
foo(); foo(); foo(
    $a,
    $b
);
$g = array( 1, 2 ); $h = array(1,2);
foo( /* c */ $a /* d */);
foo(/* c */ $a /* d */);
foo($tab);
$x = fn($a) => ($a);
new Foo(...$a); isset($a[0]); list($q, $w) = $z;
foo($a, );
match($a) { 1 => (2), };
$y = $o->m((int)$a);
$y = ((($a)));
foo($a) (int) $b;
"#
    );
}

#[test]
fn spaces_inside_parentheses_not_a_string() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\SpacesInsideParenthesesFixer"#,
            r#"{"space": true}"#,
            SPACES_INSIDE_PARENTHESES_SINGLE_INPUT,
        ),
        r#"<?php
if ($a) { foo($b); }
function bar($x,$y) {}
$a = (int) $b; $c = ( string )$d; $e = ($f);
foo(); foo(); foo(
    $a,
    $b
);
$g = array( 1, 2 ); $h = array(1,2);
foo( /* c */ $a /* d */);
foo(/* c */ $a /* d */);
foo($tab);
$x = fn($a) => ($a);
new Foo(...$a); isset($a[0]); list($q, $w) = $z;
foo($a, );
match($a) { 1 => (2), };
$y = $o->m((int)$a);
$y = ((($a)));
foo($a) (int) $b;
"#
    );
}

#[test]
fn spaces_inside_parentheses_single_edges() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\SpacesInsideParenthesesFixer"#,
            r#"{"space": "single"}"#,
            r#"<?php (int)$a; ( );(
);( // c
$a); (unset) $a; f((array) $b); f(( array ) $b); $a[(int)$b]; (integer)
$a; if (!(bool)$a) {} ( $a
); (
$a );"#,
        ),
        r#"<?php (int)$a; ();(
);( // c
$a ); (unset) $a; f( (array) $b ); f( ( array ) $b ); $a[(int)$b]; (integer)
$a; if ( !(bool)$a ) {} ( $a
); (
$a );"#
    );
}

const STATEMENT_INDENTATION_STICK_COMMENT_INPUT: &str = r#"<?php
if ($foo) {
    echo 'foo';
    // this is treated as comment of `if` block, as `stick_comment_to_next_continuous_control_statement` is disabled
} else {
    $bar = 1;
// bar
}
if ($foo) {
    echo 'foo';
// this is treated as comment of `elseif(1)` block
} elseif (1) {
    echo 'bar';
        # hash
} elseif (2) {
    /* block */
} else {
    echo 'baz';
}
if ($a) {
  // only comment
} else {
}
if ($a) {
    $b;
    /** doc */
} else {
}
try {
    $a;
    // c
} catch (E $e) {
    // d
} finally {
}
do {
  $a;
     // w
} while (1);
if ($a) {
    $b;
    // one

    // two
} else {
}
if ($a):
    $b;
        // alt
else:
endif;
switch ($a) {
    case 1:
        if ($b) {
            $c;
                // deep
        } elseif ($d) {
        }
}
"#;

#[test]
fn statement_indentation_stick_comment() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\StatementIndentationFixer"#,
            r#"{"stick_comment_to_next_continuous_control_statement": true}"#,
            STATEMENT_INDENTATION_STICK_COMMENT_INPUT,
        ),
        r#"<?php
if ($foo) {
    echo 'foo';
// this is treated as comment of `if` block, as `stick_comment_to_next_continuous_control_statement` is disabled
} else {
    $bar = 1;
    // bar
}
if ($foo) {
    echo 'foo';
// this is treated as comment of `elseif(1)` block
} elseif (1) {
    echo 'bar';
# hash
} elseif (2) {
    /* block */
} else {
    echo 'baz';
}
if ($a) {
    // only comment
} else {
}
if ($a) {
    $b;
    /** doc */
} else {
}
try {
    $a;
    // c
} catch (E $e) {
    // d
} finally {
}
do {
    $a;
    // w
} while (1);
if ($a) {
    $b;
// one

// two
} else {
}
if ($a):
    $b;
    // alt
else:
endif;
switch ($a) {
    case 1:
        if ($b) {
            $c;
        // deep
        } elseif ($d) {
        }
}
"#
    );
}

#[test]
fn statement_indentation_no_stick_comment() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\StatementIndentationFixer"#,
            r#"{"stick_comment_to_next_continuous_control_statement": false}"#,
            STATEMENT_INDENTATION_STICK_COMMENT_INPUT,
        ),
        r#"<?php
if ($foo) {
    echo 'foo';
    // this is treated as comment of `if` block, as `stick_comment_to_next_continuous_control_statement` is disabled
} else {
    $bar = 1;
    // bar
}
if ($foo) {
    echo 'foo';
    // this is treated as comment of `elseif(1)` block
} elseif (1) {
    echo 'bar';
    # hash
} elseif (2) {
    /* block */
} else {
    echo 'baz';
}
if ($a) {
    // only comment
} else {
}
if ($a) {
    $b;
    /** doc */
} else {
}
try {
    $a;
    // c
} catch (E $e) {
    // d
} finally {
}
do {
    $a;
    // w
} while (1);
if ($a) {
    $b;
    // one

    // two
} else {
}
if ($a):
    $b;
    // alt
else:
endif;
switch ($a) {
    case 1:
        if ($b) {
            $c;
            // deep
        } elseif ($d) {
        }
}
"#
    );
}

#[test]
fn statement_indentation_stick_not_a_bool() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\StatementIndentationFixer"#,
            r#"{"stick_comment_to_next_continuous_control_statement": "yes"}"#,
            STATEMENT_INDENTATION_STICK_COMMENT_INPUT,
        ),
        r#"<?php
if ($foo) {
    echo 'foo';
    // this is treated as comment of `if` block, as `stick_comment_to_next_continuous_control_statement` is disabled
} else {
    $bar = 1;
    // bar
}
if ($foo) {
    echo 'foo';
    // this is treated as comment of `elseif(1)` block
} elseif (1) {
    echo 'bar';
    # hash
} elseif (2) {
    /* block */
} else {
    echo 'baz';
}
if ($a) {
    // only comment
} else {
}
if ($a) {
    $b;
    /** doc */
} else {
}
try {
    $a;
    // c
} catch (E $e) {
    // d
} finally {
}
do {
    $a;
    // w
} while (1);
if ($a) {
    $b;
    // one

    // two
} else {
}
if ($a):
    $b;
    // alt
else:
endif;
switch ($a) {
    case 1:
        if ($b) {
            $c;
            // deep
        } elseif ($d) {
        }
}
"#
    );
}

#[test]
fn statement_indentation_stick_class() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\StatementIndentationFixer"#,
            r#"{"stick_comment_to_next_continuous_control_statement": true}"#,
            r#"<?php
class A {
  function f() {
        if ($a) {
          return 1;
    // c1
    // c2
        } else if ($b) {
            return 2;
            // c3
        } else {
            return 3;
        // c4
        }
  }
}
"#,
        ),
        r#"<?php
class A {
    function f() {
        if ($a) {
            return 1;
        // c1
        // c2
        } else if ($b) {
            return 2;
        // c3
        } else {
            return 3;
            // c4
        }
    }
}
"#
    );
}

const TYPE_DECLARATION_SPACES_CONSTANT_INPUT: &str = r#"<?php
class Foo
{
    public int  $bar;
    protected ?string$baz;
    private static A|B   $q;
    const int   X = 1;
    public const string|int	Y = 'a', Z = 'b';
    const   W = 2;
    final protected const \Foo\Bar  V = null;
    const ?array
        U = [];
    const int/* c */T = 1;
    const LIST = 1;
    const int   ARRAY = 1;
    public function baz(string     $a, array$b, callable   ...$c): void
    {
        $f = function (int  $x) use ($a) {};
        $g = fn (?Foo  &$y) => 1;
    }
    public function __construct(private readonly int   $p, public array|null  $r = null) {}
}
function foo(bool   $flag,
    int
    $n) {}
const   GLOBAL_ONE = 1;
use const A\B;
enum E { const self   F = self::G; case G; }
interface I { const int	J = 1; }
"#;

#[test]
fn type_declaration_spaces_constant() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer"#,
            r#"{"elements": ["constant"]}"#,
            TYPE_DECLARATION_SPACES_CONSTANT_INPUT,
        ),
        r#"<?php
class Foo
{
    public int  $bar;
    protected ?string$baz;
    private static A|B   $q;
    const int X = 1;
    public const string|int Y = 'a', Z = 'b';
    const   W = 2;
    final protected const \Foo\Bar V = null;
    const ?array
        U = [];
    const int/* c */T = 1;
    const LIST = 1;
    const int ARRAY = 1;
    public function baz(string     $a, array$b, callable   ...$c): void
    {
        $f = function (int  $x) use ($a) {};
        $g = fn (?Foo  &$y) => 1;
    }
    public function __construct(private readonly int   $p, public array|null  $r = null) {}
}
function foo(bool   $flag,
    int
    $n) {}
const   GLOBAL_ONE = 1;
use const A\B;
enum E { const self F = self::G; case G; }
interface I { const int J = 1; }
"#
    );
}

#[test]
fn type_declaration_spaces_function() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer"#,
            r#"{"elements": ["function"]}"#,
            TYPE_DECLARATION_SPACES_CONSTANT_INPUT,
        ),
        r#"<?php
class Foo
{
    public int  $bar;
    protected ?string$baz;
    private static A|B   $q;
    const int   X = 1;
    public const string|int	Y = 'a', Z = 'b';
    const   W = 2;
    final protected const \Foo\Bar  V = null;
    const ?array
        U = [];
    const int/* c */T = 1;
    const LIST = 1;
    const int   ARRAY = 1;
    public function baz(string $a, array $b, callable   ...$c): void
    {
        $f = function (int $x) use ($a) {};
        $g = fn (?Foo  &$y) => 1;
    }
    public function __construct(private readonly int $p, public array|null $r = null) {}
}
function foo(bool $flag,
    int
    $n) {}
const   GLOBAL_ONE = 1;
use const A\B;
enum E { const self   F = self::G; case G; }
interface I { const int	J = 1; }
"#
    );
}

#[test]
fn type_declaration_spaces_property() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer"#,
            r#"{"elements": ["property"]}"#,
            TYPE_DECLARATION_SPACES_CONSTANT_INPUT,
        ),
        r#"<?php
class Foo
{
    public int $bar;
    protected ?string $baz;
    private static A|B $q;
    const int   X = 1;
    public const string|int	Y = 'a', Z = 'b';
    const   W = 2;
    final protected const \Foo\Bar  V = null;
    const ?array
        U = [];
    const int/* c */T = 1;
    const LIST = 1;
    const int   ARRAY = 1;
    public function baz(string     $a, array$b, callable   ...$c): void
    {
        $f = function (int  $x) use ($a) {};
        $g = fn (?Foo  &$y) => 1;
    }
    public function __construct(private readonly int   $p, public array|null  $r = null) {}
}
function foo(bool   $flag,
    int
    $n) {}
const   GLOBAL_ONE = 1;
use const A\B;
enum E { const self   F = self::G; case G; }
interface I { const int	J = 1; }
"#
    );
}

#[test]
fn type_declaration_spaces_all() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer"#,
            r#"{"elements": ["function", "property", "constant"]}"#,
            TYPE_DECLARATION_SPACES_CONSTANT_INPUT,
        ),
        r#"<?php
class Foo
{
    public int $bar;
    protected ?string $baz;
    private static A|B $q;
    const int X = 1;
    public const string|int Y = 'a', Z = 'b';
    const   W = 2;
    final protected const \Foo\Bar V = null;
    const ?array
        U = [];
    const int/* c */T = 1;
    const LIST = 1;
    const int ARRAY = 1;
    public function baz(string $a, array $b, callable   ...$c): void
    {
        $f = function (int $x) use ($a) {};
        $g = fn (?Foo  &$y) => 1;
    }
    public function __construct(private readonly int $p, public array|null $r = null) {}
}
function foo(bool $flag,
    int
    $n) {}
const   GLOBAL_ONE = 1;
use const A\B;
enum E { const self F = self::G; case G; }
interface I { const int J = 1; }
"#
    );
}

#[test]
fn type_declaration_spaces_none() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer"#,
            r#"{"elements": []}"#,
            TYPE_DECLARATION_SPACES_CONSTANT_INPUT,
        ),
        TYPE_DECLARATION_SPACES_CONSTANT_INPUT
    );
}

#[test]
fn type_declaration_spaces_mixed_items() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer"#,
            r#"{"elements": ["constant", 1, null, "function"]}"#,
            TYPE_DECLARATION_SPACES_CONSTANT_INPUT,
        ),
        r#"<?php
class Foo
{
    public int  $bar;
    protected ?string$baz;
    private static A|B   $q;
    const int X = 1;
    public const string|int Y = 'a', Z = 'b';
    const   W = 2;
    final protected const \Foo\Bar V = null;
    const ?array
        U = [];
    const int/* c */T = 1;
    const LIST = 1;
    const int ARRAY = 1;
    public function baz(string $a, array $b, callable   ...$c): void
    {
        $f = function (int $x) use ($a) {};
        $g = fn (?Foo  &$y) => 1;
    }
    public function __construct(private readonly int $p, public array|null $r = null) {}
}
function foo(bool $flag,
    int
    $n) {}
const   GLOBAL_ONE = 1;
use const A\B;
enum E { const self F = self::G; case G; }
interface I { const int J = 1; }
"#
    );
}

#[test]
fn type_declaration_spaces_not_a_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer"#,
            r#"{"elements": "constant"}"#,
            TYPE_DECLARATION_SPACES_CONSTANT_INPUT,
        ),
        r#"<?php
class Foo
{
    public int $bar;
    protected ?string $baz;
    private static A|B $q;
    const int   X = 1;
    public const string|int	Y = 'a', Z = 'b';
    const   W = 2;
    final protected const \Foo\Bar  V = null;
    const ?array
        U = [];
    const int/* c */T = 1;
    const LIST = 1;
    const int   ARRAY = 1;
    public function baz(string $a, array $b, callable   ...$c): void
    {
        $f = function (int $x) use ($a) {};
        $g = fn (?Foo  &$y) => 1;
    }
    public function __construct(private readonly int $p, public array|null $r = null) {}
}
function foo(bool $flag,
    int
    $n) {}
const   GLOBAL_ONE = 1;
use const A\B;
enum E { const self   F = self::G; case G; }
interface I { const int	J = 1; }
"#
    );
}

#[test]
fn type_declaration_spaces_object() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypeDeclarationSpacesFixer"#,
            r#"{"elements": {"0": "constant"}}"#,
            TYPE_DECLARATION_SPACES_CONSTANT_INPUT,
        ),
        r#"<?php
class Foo
{
    public int $bar;
    protected ?string $baz;
    private static A|B $q;
    const int   X = 1;
    public const string|int	Y = 'a', Z = 'b';
    const   W = 2;
    final protected const \Foo\Bar  V = null;
    const ?array
        U = [];
    const int/* c */T = 1;
    const LIST = 1;
    const int   ARRAY = 1;
    public function baz(string $a, array $b, callable   ...$c): void
    {
        $f = function (int $x) use ($a) {};
        $g = fn (?Foo  &$y) => 1;
    }
    public function __construct(private readonly int $p, public array|null $r = null) {}
}
function foo(bool $flag,
    int
    $n) {}
const   GLOBAL_ONE = 1;
use const A\B;
enum E { const self   F = self::G; case G; }
interface I { const int	J = 1; }
"#
    );
}

const TYPES_SPACES_SINGLE_INPUT: &str = r#"<?php
try {
    new Foo();
} catch (ErrorA|ErrorB $e) {
    echo 1;
} catch (ErrorC | ErrorD  |  \ErrorE $e) {
} catch (A
    | B $e) {
} catch (	A	|	B	$e) {
}
function foo(int | string $x, A&B $y, (A & B)|null $z, ?int $n): int  |  null {}
class X {
    public int |string $a;
    private A &B $b;
    protected int|	string $c;
    public function m(int
        | string $p, self|static | null $q): static|	null {}
}
$f = fn (int|string $a): A | B => $a | $b & $c;
$g = function (A|B &$r) use ($x): X&Y {};
$bit = 1 | 2; $and = $a & $b;
abstract class Y { abstract function n(): iterable | \Traversable; }
"#;

#[test]
fn types_spaces_single() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer"#,
            r#"{"space": "single"}"#,
            TYPES_SPACES_SINGLE_INPUT,
        ),
        "<?php
try {
    new Foo();
} catch (ErrorA | ErrorB $e) {
    echo 1;
} catch (ErrorC | ErrorD | \\ErrorE $e) {
} catch (A
    | B $e) {
} catch (\tA | B\t$e) {
}
function foo(int | string $x, A & B $y, (A & B) | null $z, ?int $n): int | null {}
class X {
    public int | string $a;
    private A & B $b;
    protected int | string $c;
    public function m(int
        | string $p, self | static | null $q): static | null {}
}
$f = fn (int | string $a): A | B => $a | $b & $c;
$g = function (A | B &$r) use ($x): X & Y {};
$bit = 1 | 2; $and = $a & $b;
abstract class Y { abstract function n(): iterable | \\Traversable; }
"
    );
}

#[test]
fn types_spaces_none() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer"#,
            r#"{"space": "none"}"#,
            TYPES_SPACES_SINGLE_INPUT,
        ),
        "<?php
try {
    new Foo();
} catch (ErrorA|ErrorB $e) {
    echo 1;
} catch (ErrorC|ErrorD|\\ErrorE $e) {
} catch (A
    |B $e) {
} catch (\tA|B\t$e) {
}
function foo(int|string $x, A&B $y, (A&B)|null $z, ?int $n): int|null {}
class X {
    public int|string $a;
    private A&B $b;
    protected int|string $c;
    public function m(int
        |string $p, self|static|null $q): static|null {}
}
$f = fn (int|string $a): A|B => $a | $b & $c;
$g = function (A|B &$r) use ($x): X&Y {};
$bit = 1 | 2; $and = $a & $b;
abstract class Y { abstract function n(): iterable|\\Traversable; }
"
    );
}

#[test]
fn types_spaces_single_catch_none() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer"#,
            r#"{"space": "single", "space_multiple_catch": "none"}"#,
            TYPES_SPACES_SINGLE_INPUT,
        ),
        "<?php
try {
    new Foo();
} catch (ErrorA|ErrorB $e) {
    echo 1;
} catch (ErrorC|ErrorD|\\ErrorE $e) {
} catch (A
    |B $e) {
} catch (\tA|B\t$e) {
}
function foo(int | string $x, A & B $y, (A & B) | null $z, ?int $n): int | null {}
class X {
    public int | string $a;
    private A & B $b;
    protected int | string $c;
    public function m(int
        | string $p, self | static | null $q): static | null {}
}
$f = fn (int | string $a): A | B => $a | $b & $c;
$g = function (A | B &$r) use ($x): X & Y {};
$bit = 1 | 2; $and = $a & $b;
abstract class Y { abstract function n(): iterable | \\Traversable; }
"
    );
}

#[test]
fn types_spaces_none_catch_single() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer"#,
            r#"{"space": "none", "space_multiple_catch": "single"}"#,
            TYPES_SPACES_SINGLE_INPUT,
        ),
        "<?php
try {
    new Foo();
} catch (ErrorA | ErrorB $e) {
    echo 1;
} catch (ErrorC | ErrorD | \\ErrorE $e) {
} catch (A
    | B $e) {
} catch (\tA | B\t$e) {
}
function foo(int|string $x, A&B $y, (A&B)|null $z, ?int $n): int|null {}
class X {
    public int|string $a;
    private A&B $b;
    protected int|string $c;
    public function m(int
        |string $p, self|static|null $q): static|null {}
}
$f = fn (int|string $a): A|B => $a | $b & $c;
$g = function (A|B &$r) use ($x): X&Y {};
$bit = 1 | 2; $and = $a & $b;
abstract class Y { abstract function n(): iterable|\\Traversable; }
"
    );
}

#[test]
fn types_spaces_catch_single_only() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer"#,
            r#"{"space_multiple_catch": "single"}"#,
            TYPES_SPACES_SINGLE_INPUT,
        ),
        "<?php
try {
    new Foo();
} catch (ErrorA | ErrorB $e) {
    echo 1;
} catch (ErrorC | ErrorD | \\ErrorE $e) {
} catch (A
    | B $e) {
} catch (\tA | B\t$e) {
}
function foo(int|string $x, A&B $y, (A&B)|null $z, ?int $n): int|null {}
class X {
    public int|string $a;
    private A&B $b;
    protected int|string $c;
    public function m(int
        |string $p, self|static|null $q): static|null {}
}
$f = fn (int|string $a): A|B => $a | $b & $c;
$g = function (A|B &$r) use ($x): X&Y {};
$bit = 1 | 2; $and = $a & $b;
abstract class Y { abstract function n(): iterable|\\Traversable; }
"
    );
}

#[test]
fn types_spaces_catch_null() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer"#,
            r#"{"space": "single", "space_multiple_catch": null}"#,
            TYPES_SPACES_SINGLE_INPUT,
        ),
        "<?php
try {
    new Foo();
} catch (ErrorA | ErrorB $e) {
    echo 1;
} catch (ErrorC | ErrorD | \\ErrorE $e) {
} catch (A
    | B $e) {
} catch (\tA | B\t$e) {
}
function foo(int | string $x, A & B $y, (A & B) | null $z, ?int $n): int | null {}
class X {
    public int | string $a;
    private A & B $b;
    protected int | string $c;
    public function m(int
        | string $p, self | static | null $q): static | null {}
}
$f = fn (int | string $a): A | B => $a | $b & $c;
$g = function (A | B &$r) use ($x): X & Y {};
$bit = 1 | 2; $and = $a & $b;
abstract class Y { abstract function n(): iterable | \\Traversable; }
"
    );
}

#[test]
fn types_spaces_catch_none_only() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer"#,
            r#"{"space_multiple_catch": "none"}"#,
            TYPES_SPACES_SINGLE_INPUT,
        ),
        "<?php
try {
    new Foo();
} catch (ErrorA|ErrorB $e) {
    echo 1;
} catch (ErrorC|ErrorD|\\ErrorE $e) {
} catch (A
    |B $e) {
} catch (\tA|B\t$e) {
}
function foo(int|string $x, A&B $y, (A&B)|null $z, ?int $n): int|null {}
class X {
    public int|string $a;
    private A&B $b;
    protected int|string $c;
    public function m(int
        |string $p, self|static|null $q): static|null {}
}
$f = fn (int|string $a): A|B => $a | $b & $c;
$g = function (A|B &$r) use ($x): X&Y {};
$bit = 1 | 2; $and = $a & $b;
abstract class Y { abstract function n(): iterable|\\Traversable; }
"
    );
}

#[test]
fn types_spaces_odd_values() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\TypesSpacesFixer"#,
            r#"{"space": 1, "space_multiple_catch": "other"}"#,
            TYPES_SPACES_SINGLE_INPUT,
        ),
        "<?php
try {
    new Foo();
} catch (ErrorA|ErrorB $e) {
    echo 1;
} catch (ErrorC|ErrorD|\\ErrorE $e) {
} catch (A
    |B $e) {
} catch (\tA|B\t$e) {
}
function foo(int|string $x, A&B $y, (A&B)|null $z, ?int $n): int|null {}
class X {
    public int|string $a;
    private A&B $b;
    protected int|string $c;
    public function m(int
        |string $p, self|static|null $q): static|null {}
}
$f = fn (int|string $a): A|B => $a | $b & $c;
$g = function (A|B &$r) use ($x): X&Y {};
$bit = 1 | 2; $and = $a & $b;
abstract class Y { abstract function n(): iterable|\\Traversable; }
"
    );
}
