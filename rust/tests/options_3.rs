//! Rule options; the expected code comes from blink.

use ecs_rust::config::default_fixers;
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

#[test]
fn annotation_remove_ecs_set() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocAnnotationRemoveFixer"#,
            r#"{"annotations": ["author", "package", "group", "category"]}"#,
            r#"<?php
/**
 * Foo
 * @author X
 * @Package y
 * @see z
 * @group-a b
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * Foo
 * @Package y
 * @see z
 * @group-a b
 */
class A {}
"#
    );
}

#[test]
fn annotation_remove_case_insensitive() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocAnnotationRemoveFixer"#,
            r#"{"annotations": ["package", "SEE", "group-a"], "case_sensitive": false}"#,
            r#"<?php
/**
 * Foo
 * @author X
 * @Package y
 * @see z
 * @group-a b
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * Foo
 * @author X
 */
class A {}
"#
    );
}

#[test]
fn annotation_remove_case_sensitive() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocAnnotationRemoveFixer"#,
            r#"{"annotations": ["package", "Package"]}"#,
            r#"<?php
/**
 * Foo
 * @author X
 * @Package y
 * @see z
 * @group-a b
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * Foo
 * @author X
 * @see z
 * @group-a b
 */
class A {}
"#
    );
}

#[test]
fn annotation_remove_empty_list() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocAnnotationRemoveFixer"#,
            r#"{"annotations": []}"#,
            r#"<?php
/**
 * Foo
 * @author X
 * @Package y
 * @see z
 * @group-a b
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * Foo
 * @author X
 * @Package y
 * @see z
 * @group-a b
 */
class A {}
"#
    );
}

#[test]
fn tag_type_inline_inheritdoc() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagTypeFixer"#,
            r#"{"tags": {"inheritdoc": "inline"}}"#,
            r#"<?php
/**
 * {@inheritDoc}
 */
function a() {}
/**
 * @see Foo
 * {@param int $a}
 * Text {@see Bar} text
 */
function b($a) {}
/**
 * @inheritdoc
 */
function c() {}
"#,
        ),
        r#"<?php
/**
 * {@inheritDoc}
 */
function a() {}
/**
 * @see Foo
 * {@param int $a}
 * Text {@see Bar} text
 */
function b($a) {}
/**
 * {@inheritdoc}
 */
function c() {}
"#
    );
}

#[test]
fn tag_type_off() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagTypeFixer"#,
            r#"{"tags": []}"#,
            r#"<?php
/**
 * {@inheritDoc}
 */
function a() {}
/**
 * @see Foo
 * {@param int $a}
 * Text {@see Bar} text
 */
function b($a) {}
/**
 * @inheritdoc
 */
function c() {}
"#,
        ),
        r#"<?php
/**
 * {@inheritDoc}
 */
function a() {}
/**
 * @see Foo
 * {@param int $a}
 * Text {@see Bar} text
 */
function b($a) {}
/**
 * @inheritdoc
 */
function c() {}
"#
    );
}

#[test]
fn tag_type_invalid_keeps_default() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagTypeFixer"#,
            r#"{"tags": {"see": "bogus"}}"#,
            r#"<?php
/**
 * {@inheritDoc}
 */
function a() {}
/**
 * @see Foo
 * {@param int $a}
 * Text {@see Bar} text
 */
function b($a) {}
/**
 * @inheritdoc
 */
function c() {}
"#,
        ),
        r#"<?php
/**
 * @inheritDoc
 */
function a() {}
/**
 * @see Foo
 * {@param int $a}
 * Text {@see Bar} text
 */
function b($a) {}
/**
 * @inheritdoc
 */
function c() {}
"#
    );
}

#[test]
fn tag_type_mixed() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocTagTypeFixer"#,
            r#"{"tags": {"see": "inline", "Param": "annotation", "inheritDoc": "annotation"}}"#,
            r#"<?php
/**
 * {@inheritDoc}
 */
function a() {}
/**
 * @see Foo
 * {@param int $a}
 * Text {@see Bar} text
 */
function b($a) {}
/**
 * @inheritdoc
 */
function c() {}
"#,
        ),
        r#"<?php
/**
 * @inheritDoc
 */
function a() {}
/**
 * {@see Foo}
 * {@param int $a}
 * Text {@see Bar} text
 */
function b($a) {}
/**
 * @inheritdoc
 */
function c() {}
"#
    );
}

#[test]
fn order_ecs_set() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderFixer"#,
            r#"{"order": ["param", "return", "throws"]}"#,
            r#"<?php
/**
 * @return int
 * @throws E
 * @phpstan-param int $a
 * @param int $a
 * @template T
 */
function a($a) {}
"#,
        ),
        r#"<?php
/**
 * @param int $a
 * @phpstan-param int $a
 * @return int
 * @throws E
 * @template T
 */
function a($a) {}
"#
    );
}

#[test]
fn order_custom_with_variant() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderFixer"#,
            r#"{"order": ["template", "phpstan-param", "param", "throws", "return"]}"#,
            r#"<?php
/**
 * @return int
 * @throws E
 * @phpstan-param int $a
 * @param int $a
 * @template T
 */
function a($a) {}
"#,
        ),
        r#"<?php
/**
 * @template T
 * @phpstan-param int $a
 * @param int $a
 * @throws E
 * @return int
 */
function a($a) {}
"#
    );
}

#[test]
fn order_too_short_keeps_default() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderFixer"#,
            r#"{"order": ["return"]}"#,
            r#"<?php
/**
 * @return int
 * @throws E
 * @phpstan-param int $a
 * @param int $a
 * @template T
 */
function a($a) {}
"#,
        ),
        r#"<?php
/**
 * @param int $a
 * @phpstan-param int $a
 * @throws E
 * @return int
 * @template T
 */
function a($a) {}
"#
    );
}

#[test]
fn order_duplicate_keeps_default() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocOrderFixer"#,
            r#"{"order": ["return", "param", "return"]}"#,
            r#"<?php
/**
 * @return int
 * @throws E
 * @phpstan-param int $a
 * @param int $a
 * @template T
 */
function a($a) {}
"#,
        ),
        r#"<?php
/**
 * @param int $a
 * @phpstan-param int $a
 * @throws E
 * @return int
 * @template T
 */
function a($a) {}
"#
    );
}

#[test]
fn separation_ecs_set() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocSeparationFixer"#,
            r#"{"groups": [["deprecated", "link", "see", "since"], ["author", "copyright", "license"], ["category", "package", "subpackage"], ["property", "property-read", "property-write"], ["param", "return"]]}"#,
            r#"<?php
/**
 * Desc
 * @param int $a
 *
 * @return int
 * @phpstan-param int $a
 * @psalm-return int
 * @see X
 * @link Y
 * @custom z
 * @other w
 */
function a($a) {}
"#,
        ),
        r#"<?php
/**
 * Desc
 *
 * @param int $a
 * @return int
 *
 * @phpstan-param int $a
 *
 * @psalm-return int
 *
 * @see X
 * @link Y
 *
 * @custom z
 *
 * @other w
 */
function a($a) {}
"#
    );
}

#[test]
fn separation_wildcards_skip_unlisted() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocSeparationFixer"#,
            r#"{"groups": [["param", "return"], ["phpstan-*", "psalm-*"]], "skip_unlisted_annotations": true}"#,
            r#"<?php
/**
 * Desc
 * @param int $a
 *
 * @return int
 * @phpstan-param int $a
 * @psalm-return int
 * @see X
 * @link Y
 * @custom z
 * @other w
 */
function a($a) {}
"#,
        ),
        r#"<?php
/**
 * Desc
 *
 * @param int $a
 * @return int
 *
 * @phpstan-param int $a
 * @psalm-return int
 *
 * @see X
 * @link Y
 * @custom z
 * @other w
 */
function a($a) {}
"#
    );
}

#[test]
fn separation_groups_object() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocSeparationFixer"#,
            r#"{"groups": {"1": ["see", "link"], "0": ["param", "phpstan-param"]}}"#,
            r#"<?php
/**
 * Desc
 * @param int $a
 *
 * @return int
 * @phpstan-param int $a
 * @psalm-return int
 * @see X
 * @link Y
 * @custom z
 * @other w
 */
function a($a) {}
"#,
        ),
        r#"<?php
/**
 * Desc
 *
 * @param int $a
 *
 * @return int
 *
 * @phpstan-param int $a
 *
 * @psalm-return int
 *
 * @see X
 * @link Y
 *
 * @custom z
 *
 * @other w
 */
function a($a) {}
"#
    );
}

#[test]
fn separation_skip_unlisted_default_groups() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocSeparationFixer"#,
            r#"{"skip_unlisted_annotations": true}"#,
            r#"<?php
/**
 * Desc
 * @param int $a
 *
 * @return int
 * @phpstan-param int $a
 * @psalm-return int
 * @see X
 * @link Y
 * @custom z
 * @other w
 */
function a($a) {}
"#,
        ),
        r#"<?php
/**
 * Desc
 *
 * @param int $a
 *
 * @return int
 * @phpstan-param int $a
 * @psalm-return int
 *
 * @see X
 * @link Y
 *
 * @custom z
 * @other w
 */
function a($a) {}
"#
    );
}

#[test]
fn align_ecs_set() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocAlignFixer"#,
            r#"{"align": "left", "spacing": {"param": 2}}"#,
            r#"<?php
/**
 * @param int $a The a
 *   goes on
 * @param string|null $long Long
 * @return int Result
 * @throws E When
 * @property-read int $p
 */
function a($a, $long) {}
/**
 * @method static int foo(int $a) Foo
 * @method string barBaz() Bar
 * @var int
 */
class B {}
"#,
        ),
        r#"<?php
/**
 * @param  int  $a  The a
 *                  goes on
 * @param  string|null  $long  Long
 * @return int Result
 * @throws E When
 * @property-read int $p
 */
function a($a, $long) {}
/**
 * @method static int foo(int $a) Foo
 * @method string barBaz() Bar
 * @var int
 */
class B {}
"#
    );
}

#[test]
fn align_vertical_spacing() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocAlignFixer"#,
            r#"{"spacing": {"param": 2, "_default": 3}, "tags": ["param", "return", "throws", "property-read", "method", "var"]}"#,
            r#"<?php
/**
 * @param int $a The a
 *   goes on
 * @param string|null $long Long
 * @return int Result
 * @throws E When
 * @property-read int $p
 */
function a($a, $long) {}
/**
 * @method static int foo(int $a) Foo
 * @method string barBaz() Bar
 * @var int
 */
class B {}
"#,
        ),
        r#"<?php
/**
 * @param          int          $a     The a
 *                                     goes on
 * @param          string|null  $long  Long
 * @return          int           Result
 * @throws          E             When
 * @property-read   int           $p
 */
function a($a, $long) {}
/**
 * @method   static   int      foo(int $a)   Foo
 * @method            string   barBaz()      Bar
 * @var               int
 */
class B {}
"#
    );
}

#[test]
fn align_left_spacing_int() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocAlignFixer"#,
            r#"{"align": "left", "spacing": 2}"#,
            r#"<?php
/**
 * @param int $a The a
 *   goes on
 * @param string|null $long Long
 * @return int Result
 * @throws E When
 * @property-read int $p
 */
function a($a, $long) {}
/**
 * @method static int foo(int $a) Foo
 * @method string barBaz() Bar
 * @var int
 */
class B {}
"#,
        ),
        r#"<?php
/**
 * @param  int  $a  The a
 *                  goes on
 * @param  string|null  $long  Long
 * @return  int  Result
 * @throws  E  When
 * @property-read int $p
 */
function a($a, $long) {}
/**
 * @method  static  int  foo(int $a)  Foo
 * @method  string  barBaz()  Bar
 * @var  int
 */
class B {}
"#
    );
}

#[test]
fn align_invalid_spacing() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\PhpdocAlignFixer"#,
            r#"{"spacing": 0, "tags": {"0": "param", "2": "return"}}"#,
            r#"<?php
/**
 * @param int $a The a
 *   goes on
 * @param string|null $long Long
 * @return int Result
 * @throws E When
 * @property-read int $p
 */
function a($a, $long) {}
/**
 * @method static int foo(int $a) Foo
 * @method string barBaz() Bar
 * @var int
 */
class B {}
"#,
        ),
        r#"<?php
/**
 * @param  int         $a    The a
 *                           goes on
 * @param  string|null $long Long
 * @return int         Result
 * @throws E When
 * @property-read int $p
 */
function a($a, $long) {}
/**
 * @method static int foo(int $a) Foo
 * @method string barBaz() Bar
 * @var int
 */
class B {}
"#
    );
}

#[test]
fn superfluous_allow_mixed_unused() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer"#,
            r#"{"allow_mixed": true, "allow_unused_params": true}"#,
            r#"<?php
class A {
    /**
     * {@inheritdoc}
     *
     * @param mixed $a
     * @param int $b
     * @param int $gone
     * @param int $hidden
     * @return mixed
     */
    public function f($a, int $b /* , $hidden */) {}

    /**
     * @inheritDoc
     */
    public function g(): void {}
}
"#,
        ),
        r#"<?php
class A {
    /**
     * {@inheritdoc}
     *
     * @param mixed $a
     * @param int $gone
     * @param int $hidden
     * @return mixed
     */
    public function f($a, int $b /* , $hidden */) {}

    /**
     * @inheritDoc
     */
    public function g(): void {}
}
"#
    );
}

#[test]
fn superfluous_remove_inheritdoc() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer"#,
            r#"{"allow_mixed": true, "remove_inheritdoc": true}"#,
            r#"<?php
class A {
    /**
     * {@inheritdoc}
     *
     * @param mixed $a
     * @param int $b
     * @param int $gone
     * @param int $hidden
     * @return mixed
     */
    public function f($a, int $b /* , $hidden */) {}

    /**
     * @inheritDoc
     */
    public function g(): void {}
}
"#,
        ),
        r#"<?php
class A {
    /**
     *
     *
     * @param mixed $a
     * @return mixed
     */
    public function f($a, int $b /* , $hidden */) {}

    /**
     *
     */
    public function g(): void {}
}
"#
    );
}

#[test]
fn superfluous_hidden_params() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer"#,
            r#"{"allow_hidden_params": true}"#,
            r#"<?php
class A {
    /**
     * {@inheritdoc}
     *
     * @param mixed $a
     * @param int $b
     * @param int $gone
     * @param int $hidden
     * @return mixed
     */
    public function f($a, int $b /* , $hidden */) {}

    /**
     * @inheritDoc
     */
    public function g(): void {}
}
"#,
        ),
        r#"<?php
class A {
    /**
     * {@inheritdoc}
     *
     * @param int $hidden
     */
    public function f($a, int $b /* , $hidden */) {}

    /**
     * @inheritDoc
     */
    public function g(): void {}
}
"#
    );
}

#[test]
fn superfluous_defaults_spelled_out() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Phpdoc\NoSuperfluousPhpdocTagsFixer"#,
            r#"{"allow_mixed": false, "allow_unused_params": false, "remove_inheritdoc": false}"#,
            r#"<?php
class A {
    /**
     * {@inheritdoc}
     *
     * @param mixed $a
     * @param int $b
     * @param int $gone
     * @param int $hidden
     * @return mixed
     */
    public function f($a, int $b /* , $hidden */) {}

    /**
     * @inheritDoc
     */
    public function g(): void {}
}
"#,
        ),
        r#"<?php
class A {
    /**
     * {@inheritdoc}
     *
     */
    public function f($a, int $b /* , $hidden */) {}

    /**
     * @inheritDoc
     */
    public function g(): void {}
}
"#
    );
}

#[test]
fn fqst_ecs_set() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\FullyQualifiedStrictTypesFixer"#,
            r#"{"import_symbols": true, "phpdoc_tags": ["param", "return", "see", "throws", "var", "mixin"]}"#,
            r#"<?php
namespace App;

use Foo\Bar;

/**
 * @param \Foo\Bar $a
 * @return \Other\Baz
 * @see \Other\Baz::run()
 * @mixin \Other\Mixed
 */
function a(\Foo\Bar $a, \Other\Baz $b, \DateTime $c): \Other\Baz {
    new \Vendor\Lib\Thing();
    return \Other\Baz::make();
}
"#,
        ),
        r#"<?php
namespace App;

use Foo\Bar;
use Other\Baz;
use Other\Mixed;
use Vendor\Lib\Thing;

/**
 * @param Bar $a
 * @return Baz
 * @see Baz::run()
 * @mixin \Other\Mixed
 */
function a(Bar $a, Baz $b, \DateTime $c): Baz {
    new Thing();
    return Baz::make();
}
"#
    );
}

#[test]
fn fqst_import_symbols() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\FullyQualifiedStrictTypesFixer"#,
            r#"{"import_symbols": true}"#,
            r#"<?php
namespace App;

use Foo\Bar;

/**
 * @param \Foo\Bar $a
 * @return \Other\Baz
 * @see \Other\Baz::run()
 * @mixin \Other\Mixed
 */
function a(\Foo\Bar $a, \Other\Baz $b, \DateTime $c): \Other\Baz {
    new \Vendor\Lib\Thing();
    return \Other\Baz::make();
}
"#,
        ),
        r#"<?php
namespace App;

use Foo\Bar;
use Other\Baz;
use Vendor\Lib\Thing;

/**
 * @param Bar $a
 * @return Baz
 * @see Baz::run()
 * @mixin \Other\Mixed
 */
function a(Bar $a, Baz $b, \DateTime $c): Baz {
    new Thing();
    return Baz::make();
}
"#
    );
}

#[test]
fn fqst_no_phpdoc_tags() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\FullyQualifiedStrictTypesFixer"#,
            r#"{"phpdoc_tags": []}"#,
            r#"<?php
namespace App;

use Foo\Bar;

/**
 * @param \Foo\Bar $a
 * @return \Other\Baz
 * @see \Other\Baz::run()
 * @mixin \Other\Mixed
 */
function a(\Foo\Bar $a, \Other\Baz $b, \DateTime $c): \Other\Baz {
    new \Vendor\Lib\Thing();
    return \Other\Baz::make();
}
"#,
        ),
        r#"<?php
namespace App;

use Foo\Bar;

/**
 * @param \Foo\Bar $a
 * @return \Other\Baz
 * @see \Other\Baz::run()
 * @mixin \Other\Mixed
 */
function a(Bar $a, \Other\Baz $b, \DateTime $c): \Other\Baz {
    new \Vendor\Lib\Thing();
    return \Other\Baz::make();
}
"#
    );
}

#[test]
fn fqst_import_symbols_global() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\FullyQualifiedStrictTypesFixer"#,
            r#"{"import_symbols": true}"#,
            r#"<?php

/**
 * @param \Foo\Bar $a
 */
function a(\Foo\Bar $a, \DateTime $d, DateTimeImmutable $e) {
    new \Vendor\Lib\Thing();
}
"#,
        ),
        r#"<?php

use Foo\Bar;
use Vendor\Lib\Thing;
/**
 * @param Bar $a
 */
function a(Bar $a, DateTime $d, DateTimeImmutable $e) {
    new Thing();
}
"#
    );
}

#[test]
fn fqst_leading_backslash_global() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\FullyQualifiedStrictTypesFixer"#,
            r#"{"leading_backslash_in_global_namespace": true}"#,
            r#"<?php

/**
 * @param \Foo\Bar $a
 */
function a(\Foo\Bar $a, \DateTime $d, DateTimeImmutable $e) {
    new \Vendor\Lib\Thing();
}
"#,
        ),
        r#"<?php

/**
 * @param \Foo\Bar $a
 */
function a(\Foo\Bar $a, \DateTime $d, \DateTimeImmutable $e) {
    new \Vendor\Lib\Thing();
}
"#
    );
}

#[test]
fn annotation_remove_only_runs_with_options() {
    let name = r"PhpCsFixer\Fixer\Phpdoc\GeneralPhpdocAnnotationRemoveFixer";
    assert!(default_fixers().iter().all(|f| f.name() != name));
    let code = "<?php\n/**\n * @author X\n */\nclass A {}\n";
    assert_eq!(fix(name, "{}", code), code);
}

#[test]
fn function_declaration_options() {
    let class = r"PhpCsFixer\Fixer\FunctionNotation\FunctionDeclarationFixer";
    let code =
        "<?php\n$f = fn ($a,) => $a;\n$g = function ($b, ) use ($a) {};\nfunction foo ($c,) {}\n";
    assert_eq!(
        fix(class, r#"{"closure_fn_spacing": "none"}"#, code),
        "<?php\n$f = fn($a) => $a;\n$g = function ($b) use ($a) {};\nfunction foo($c) {}\n"
    );
    assert_eq!(
        fix(
            class,
            r#"{"closure_function_spacing": "none", "trailing_comma_single_line": true}"#,
            code
        ),
        "<?php\n$f = fn ($a,) => $a;\n$g = function($b,) use ($a) {};\nfunction foo($c,) {}\n"
    );
    assert_eq!(
        fix(class, "{}", code),
        "<?php\n$f = fn ($a) => $a;\n$g = function ($b) use ($a) {};\nfunction foo($c) {}\n"
    );
}

#[test]
fn unary_operator_spaces_only_dec_inc() {
    let class = r"PhpCsFixer\Fixer\Operator\UnaryOperatorSpacesFixer";
    let code = "<?php\n$a = ! $b;\n$c = $d ++;\n$e = - $f;\n$g = -- $h;\n";
    assert_eq!(
        fix(class, r#"{"only_dec_inc": true}"#, code),
        "<?php\n$a = ! $b;\n$c = $d++;\n$e = - $f;\n$g = --$h;\n"
    );
    assert_eq!(
        fix(class, r#"{"only_dec_inc": false}"#, code),
        "<?php\n$a = !$b;\n$c = $d++;\n$e = -$f;\n$g = --$h;\n"
    );
}
