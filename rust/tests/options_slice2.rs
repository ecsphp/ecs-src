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

#[test]
fn doctrine_braces_with_braces() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationBracesFixer"#,
            r#"{"syntax": "with_braces"}"#,
            r#"<?php
/**
 * @Foo
 * @Bar()
 * @Baz("a")
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * @Foo()
 * @Bar()
 * @Baz("a")
 */
class A {}
"#
    );
}

#[test]
fn doctrine_braces_without_braces() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationBracesFixer"#,
            r#"{"syntax": "without_braces"}"#,
            r#"<?php
/**
 * @Foo
 * @Bar()
 * @Baz("a")
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * @Foo
 * @Bar
 * @Baz("a")
 */
class A {}
"#
    );
}

#[test]
fn doctrine_braces_ignored_tags() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationBracesFixer"#,
            r#"{"syntax": "with_braces", "ignored_tags": ["Foo"]}"#,
            r#"<?php
/**
 * @Foo
 * @Bar()
 * @Baz("a")
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * @Foo
 * @Bar()
 * @Baz("a")
 */
class A {}
"#
    );
}

#[test]
fn doctrine_indentation_mixed_lines() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationIndentationFixer"#,
            r#"{"indent_mixed_lines": true}"#,
            r#"<?php
/**
 * @Foo({@Bar,
 *   @Baz})
 *     @Qux(
 *  a=1
 *        )
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * @Foo({@Bar,
 *     @Baz})
 * @Qux(
 *     a=1
 * )
 */
class A {}
"#
    );
}

#[test]
fn doctrine_indentation_default() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationIndentationFixer"#,
            r#"{"indent_mixed_lines": false}"#,
            r#"<?php
/**
 * @Foo({@Bar,
 *   @Baz})
 *     @Qux(
 *  a=1
 *        )
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * @Foo({@Bar,
 * @Baz})
 * @Qux(
 *     a=1
 * )
 */
class A {}
"#
    );
}

#[test]
fn doctrine_spaces_before_assignments() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationSpacesFixer"#,
            r#"{"before_argument_assignments": true, "after_argument_assignments": true, "before_array_assignments_equals": false, "after_array_assignments_equals": false, "before_array_assignments_colon": false, "after_array_assignments_colon": false}"#,
            r#"<?php
/**
 * @Foo ( a=1,b = 2 , c={"x" = 1, "y" : 2,"z":3} )
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * @Foo(a = 1, b = 2, c = {"x"=1, "y":2, "z":3})
 */
class A {}
"#
    );
}

#[test]
fn doctrine_spaces_keep_all() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationSpacesFixer"#,
            r#"{"around_parentheses": false, "around_commas": false, "before_argument_assignments": null, "after_argument_assignments": null, "before_array_assignments_equals": null, "after_array_assignments_equals": null, "before_array_assignments_colon": null, "after_array_assignments_colon": null}"#,
            r#"<?php
/**
 * @Foo ( a=1,b = 2 , c={"x" = 1, "y" : 2,"z":3} )
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * @Foo ( a=1,b = 2 , c={"x" = 1, "y" : 2,"z":3} )
 */
class A {}
"#
    );
}

#[test]
fn doctrine_spaces_ignored_tags() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationSpacesFixer"#,
            r#"{"ignored_tags": ["Foo"]}"#,
            r#"<?php
/**
 * @Foo ( a = 1 , b = 2 )
 * @Bar ( a = 1 , b = 2 )
 */
class A {}
"#,
        ),
        r#"<?php
/**
 * @Foo ( a = 1 , b = 2 )
 * @Bar(a=1, b=2)
 */
class A {}
"#
    );
}

#[test]
fn fopen_flags_without_b_mode() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\FopenFlagsFixer"#,
            r#"{"b_mode": false}"#,
            r#"<?php
$a = fopen($foo, 'rw+b');
$b = fopen($foo, 'r+bt');
$c = fopen($foo, "w");
"#,
        ),
        r#"<?php
$a = fopen($foo, 'rw+');
$b = fopen($foo, 'r+');
$c = fopen($foo, "w");
"#
    );
}

#[test]
fn fopen_flags_with_b_mode() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\FopenFlagsFixer"#,
            r#"{"b_mode": true}"#,
            r#"<?php
$a = fopen($foo, 'rw+b');
$b = fopen($foo, 'r+bt');
$c = fopen($foo, "w");
"#,
        ),
        r#"<?php
$a = fopen($foo, 'rw+b');
$b = fopen($foo, 'r+b');
$c = fopen($foo, "wb");
"#
    );
}

#[test]
fn multiline_promoted_properties_minimum() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\MultilinePromotedPropertiesFixer"#,
            r#"{"minimum_number_of_parameters": 2}"#,
            r#"<?php
class A {
    public function __construct(private int $a) {}
}
class B {
    public function __construct(private int $a, private int $b) {}
}
class C {
    public function __construct(
        private int $a
    ) {}
}
"#,
        ),
        r#"<?php
class A {
    public function __construct(private int $a) {}
}
class B {
    public function __construct(
        private int $a,
        private int $b
    ) {}
}
class C {
    public function __construct(private int $a) {}
}
"#
    );
}

#[test]
fn multiline_promoted_properties_keep_blank_lines() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\MultilinePromotedPropertiesFixer"#,
            r#"{"keep_blank_lines": true}"#,
            r#"<?php
class A {
    public function __construct(
        private int $a,

        private int $b, private int $c
    ) {}
}
"#,
        ),
        r#"<?php
class A {
    public function __construct(
        private int $a,

        private int $b,
        private int $c
    ) {}
}
"#
    );
}

#[test]
fn multiline_promoted_properties_drop_blank_lines() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\MultilinePromotedPropertiesFixer"#,
            r#"{"keep_blank_lines": false}"#,
            r#"<?php
class A {
    public function __construct(
        private int $a,

        private int $b, private int $c
    ) {}
}
"#,
        ),
        r#"<?php
class A {
    public function __construct(
        private int $a,
        private int $b,
        private int $c
    ) {}
}
"#
    );
}

#[test]
fn native_function_invocation_all() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer"#,
            r#"{"include": ["@all"]}"#,
            r#"<?php
namespace App;

function baz() {}
$a = strlen($b) + json_encode($c) + count($d) + foo($e) + \bar($f) + baz() + \is_string($g);
"#,
        ),
        r#"<?php
namespace App;

function baz() {}
$a = \strlen($b) + \json_encode($c) + \count($d) + \foo($e) + \bar($f) + baz() + \is_string($g);
"#
    );
}

#[test]
fn native_function_invocation_internal() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer"#,
            r#"{"include": ["@internal"]}"#,
            r#"<?php
namespace App;

function baz() {}
$a = strlen($b) + json_encode($c) + count($d) + foo($e) + \bar($f) + baz() + \is_string($g);
"#,
        ),
        r#"<?php
namespace App;

function baz() {}
$a = \strlen($b) + \json_encode($c) + \count($d) + foo($e) + bar($f) + baz() + \is_string($g);
"#
    );
}

#[test]
fn native_function_invocation_names() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer"#,
            r#"{"include": ["foo", "JSON_encode"], "strict": false}"#,
            r#"<?php
namespace App;

function baz() {}
$a = strlen($b) + json_encode($c) + count($d) + foo($e) + \bar($f) + baz() + \is_string($g);
"#,
        ),
        r#"<?php
namespace App;

function baz() {}
$a = strlen($b) + \json_encode($c) + count($d) + \foo($e) + \bar($f) + baz() + \is_string($g);
"#
    );
}

#[test]
fn native_function_invocation_exclude() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer"#,
            r#"{"include": ["@all"], "exclude": ["strlen", "foo"]}"#,
            r#"<?php
namespace App;

function baz() {}
$a = strlen($b) + json_encode($c) + count($d) + foo($e) + \bar($f) + baz() + \is_string($g);
"#,
        ),
        r#"<?php
namespace App;

function baz() {}
$a = strlen($b) + \json_encode($c) + \count($d) + foo($e) + \bar($f) + baz() + \is_string($g);
"#
    );
}

#[test]
fn native_function_invocation_not_strict() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer"#,
            r#"{"strict": false}"#,
            r#"<?php
namespace App;

function baz() {}
$a = strlen($b) + json_encode($c) + count($d) + foo($e) + \bar($f) + baz() + \is_string($g);
"#,
        ),
        r#"<?php
namespace App;

function baz() {}
$a = \strlen($b) + json_encode($c) + \count($d) + foo($e) + \bar($f) + baz() + \is_string($g);
"#
    );
}

#[test]
fn native_function_invocation_strict() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer"#,
            r#"{"strict": true}"#,
            r#"<?php
namespace App;

function baz() {}
$a = strlen($b) + json_encode($c) + count($d) + foo($e) + \bar($f) + baz() + \is_string($g);
"#,
        ),
        r#"<?php
namespace App;

function baz() {}
$a = \strlen($b) + json_encode($c) + \count($d) + foo($e) + bar($f) + baz() + \is_string($g);
"#
    );
}

#[test]
fn native_function_invocation_namespaced() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer"#,
            r#"{"include": ["@internal"], "scope": "namespaced"}"#,
            r#"<?php
namespace A {
    $c = count($d) + \json_encode($e);
}
namespace {
    $c = count($d) + \json_encode($e);
}
"#,
        ),
        r#"<?php
namespace A {
    $c = \count($d) + \json_encode($e);
}
namespace {
    $c = count($d) + json_encode($e);
}
"#
    );
}

#[test]
fn native_function_invocation_scope_all() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\NativeFunctionInvocationFixer"#,
            r#"{"include": ["@internal"], "scope": "all"}"#,
            r#"<?php
namespace A {
    $c = count($d) + \json_encode($e);
}
namespace {
    $c = count($d) + \json_encode($e);
}
"#,
        ),
        r#"<?php
namespace A {
    $c = \count($d) + \json_encode($e);
}
namespace {
    $c = \count($d) + \json_encode($e);
}
"#
    );
}

#[test]
fn phpdoc_to_param_type_no_scalar_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToParamTypeFixer"#,
            r#"{"scalar_types": false}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, Foo $b, $c, TKey $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#
    );
}

#[test]
fn phpdoc_to_param_type_no_union_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToParamTypeFixer"#,
            r#"{"union_types": false}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f(int $a, Foo $b, $c, TKey $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#
    );
}

#[test]
fn phpdoc_to_param_type_types_map() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToParamTypeFixer"#,
            r#"{"types_map": {"TKey": "int", "Foo": "Bar"}}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f(int $a, Bar $b, int|string $c, int $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#
    );
}

#[test]
fn phpdoc_to_param_type_defaults() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToParamTypeFixer"#,
            r#"{"scalar_types": true, "union_types": true}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f(int $a, Foo $b, int|string $c, TKey $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#
    );
}

#[test]
fn phpdoc_to_property_type_no_scalar_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToPropertyTypeFixer"#,
            r#"{"scalar_types": false}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private Foo $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private TKey $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#
    );
}

#[test]
fn phpdoc_to_property_type_no_union_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToPropertyTypeFixer"#,
            r#"{"union_types": false}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private int $a;
    /** @var Foo */
    private Foo $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private TKey $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#
    );
}

#[test]
fn phpdoc_to_property_type_types_map() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToPropertyTypeFixer"#,
            r#"{"types_map": {"TKey": "int", "Foo": "Bar"}}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private int $a;
    /** @var Foo */
    private Bar $b;
    /** @var int|string */
    private int|string $c;
    /** @var TKey */
    private int $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#
    );
}

#[test]
fn phpdoc_to_property_type_defaults() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToPropertyTypeFixer"#,
            r#"{"scalar_types": true, "union_types": true}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private int $a;
    /** @var Foo */
    private Foo $b;
    /** @var int|string */
    private int|string $c;
    /** @var TKey */
    private TKey $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#
    );
}

#[test]
fn phpdoc_to_return_type_no_scalar_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToReturnTypeFixer"#,
            r#"{"scalar_types": false}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g(): Foo {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i(): TKey {}
}
"#
    );
}

#[test]
fn phpdoc_to_return_type_no_union_types() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToReturnTypeFixer"#,
            r#"{"union_types": false}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d): int {}

    /** @return Foo */
    function g(): Foo {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i(): TKey {}
}
"#
    );
}

#[test]
fn phpdoc_to_return_type_types_map() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToReturnTypeFixer"#,
            r#"{"types_map": {"TKey": "int", "Foo": "Bar"}}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d): int {}

    /** @return Foo */
    function g(): Bar {}

    /** @return int|string */
    function h(): int|string {}

    /** @return TKey */
    function i(): int {}
}
"#
    );
}

#[test]
fn phpdoc_to_return_type_defaults() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\PhpdocToReturnTypeFixer"#,
            r#"{"scalar_types": true, "union_types": true}"#,
            r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d) {}

    /** @return Foo */
    function g() {}

    /** @return int|string */
    function h() {}

    /** @return TKey */
    function i() {}
}
"#,
        ),
        r#"<?php
class A {
    /** @var int */
    private $a;
    /** @var Foo */
    private $b;
    /** @var int|string */
    private $c;
    /** @var TKey */
    private $d;

    /**
     * @param int $a
     * @param Foo $b
     * @param int|string $c
     * @param TKey $d
     * @return int
     */
    function f($a, $b, $c, $d): int {}

    /** @return Foo */
    function g(): Foo {}

    /** @return int|string */
    function h(): int|string {}

    /** @return TKey */
    function i(): TKey {}
}
"#
    );
}

#[test]
fn nullable_default_null_remove() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\NullableTypeDeclarationForDefaultNullValueFixer"#,
            r#"{"use_nullable_type_declaration": false}"#,
            r#"<?php
function a(?string $b = null, int $c = null, int|null $d = null, null|A|B $e = null, $f = null) {}
class C {
    public function __construct(private ?int $g = null, ?int $h = null) {}
}
$i = fn (?int $j = null) => 1;
"#,
        ),
        r#"<?php
function a(string $b = null, int $c = null, int $d = null, A|B $e = null, $f = null) {}
class C {
    public function __construct(private ?int $g = null, int $h = null) {}
}
$i = fn (int $j = null) => 1;
"#
    );
}

#[test]
fn nullable_default_null_add() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\NullableTypeDeclarationForDefaultNullValueFixer"#,
            r#"{"use_nullable_type_declaration": true}"#,
            r#"<?php
function a(?string $b = null, int $c = null, int|null $d = null, null|A|B $e = null, $f = null) {}
class C {
    public function __construct(private ?int $g = null, ?int $h = null) {}
}
$i = fn (?int $j = null) => 1;
"#,
        ),
        r#"<?php
function a(?string $b = null, ?int $c = null, int|null $d = null, null|A|B $e = null, $f = null) {}
class C {
    public function __construct(private ?int $g = null, ?int $h = null) {}
}
$i = fn (?int $j = null) => 1;
"#
    );
}

#[test]
fn return_type_declaration_space_before_one() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\ReturnTypeDeclarationFixer"#,
            r#"{"space_before": "one"}"#,
            r#"<?php
function a(): int {}
function b()   :int {}
$c = fn ()
    : int => 1;
"#,
        ),
        r#"<?php
function a() : int {}
function b() : int {}
$c = fn ()
    : int => 1;
"#
    );
}

#[test]
fn return_type_declaration_space_before_none() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\ReturnTypeDeclarationFixer"#,
            r#"{"space_before": "none"}"#,
            r#"<?php
function a(): int {}
function b()   :int {}
"#,
        ),
        r#"<?php
function a(): int {}
function b(): int {}
"#
    );
}

#[test]
fn void_return_no_lambda() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\VoidReturnFixer"#,
            r#"{"fix_lambda": false}"#,
            r#"<?php
function a() {}
$b = function () {};
$c = static function () use ($d) { return; };
$e = fn () => 1;
class F { function g() {} }
"#,
        ),
        r#"<?php
function a(): void {}
$b = function () {};
$c = static function () use ($d) { return; };
$e = fn () => 1;
class F { function g(): void {} }
"#
    );
}

#[test]
fn void_return_lambda() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\FunctionNotation\VoidReturnFixer"#,
            r#"{"fix_lambda": true}"#,
            r#"<?php
function a() {}
$b = function () {};
$c = static function () use ($d) { return; };
"#,
        ),
        r#"<?php
function a(): void {}
$b = function (): void {};
$c = static function () use ($d): void { return; };
"#
    );
}

#[test]
fn global_namespace_import_all() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\GlobalNamespaceImportFixer"#,
            r#"{"import_classes": true, "import_constants": true, "import_functions": true}"#,
            r#"<?php
namespace App;

use function strlen;

class A extends \Exception {
    function f(\DateTime $a) {
        return \count($a) + \M_PI + strlen($a) + \PHP_EOL . \json_encode(new \stdClass());
    }
}
"#,
        ),
        r#"<?php
namespace App;

use function strlen;
use DateTime;
use Exception;
use stdClass;
use function count;
use function json_encode;
use const M_PI;
use const PHP_EOL;

class A extends Exception {
    function f(DateTime $a) {
        return count($a) + M_PI + strlen($a) + PHP_EOL . json_encode(new stdClass());
    }
}
"#
    );
}

#[test]
fn global_namespace_import_functions() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\GlobalNamespaceImportFixer"#,
            r#"{"import_classes": null, "import_functions": true}"#,
            r#"<?php
namespace App;

use function strlen;

class A extends \Exception {
    function f(\DateTime $a) {
        return \count($a) + \M_PI + strlen($a) + \PHP_EOL . \json_encode(new \stdClass());
    }
}
"#,
        ),
        r#"<?php
namespace App;

use function strlen;
use function count;
use function json_encode;

class A extends \Exception {
    function f(\DateTime $a) {
        return count($a) + \M_PI + strlen($a) + \PHP_EOL . json_encode(new \stdClass());
    }
}
"#
    );
}

#[test]
fn global_namespace_import_constants() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\GlobalNamespaceImportFixer"#,
            r#"{"import_classes": null, "import_constants": true}"#,
            r#"<?php
namespace App;

use function strlen;

class A extends \Exception {
    function f(\DateTime $a) {
        return \count($a) + \M_PI + strlen($a) + \PHP_EOL . \json_encode(new \stdClass());
    }
}
"#,
        ),
        r#"<?php
namespace App;

use function strlen;
use const M_PI;
use const PHP_EOL;

class A extends \Exception {
    function f(\DateTime $a) {
        return \count($a) + M_PI + strlen($a) + PHP_EOL . \json_encode(new \stdClass());
    }
}
"#
    );
}

#[test]
fn global_namespace_import_qualify_all() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\GlobalNamespaceImportFixer"#,
            r#"{"import_classes": false, "import_constants": false, "import_functions": false}"#,
            r#"<?php
namespace App;

use DateTime;
use function count;
use const PHP_EOL;
use Foo\Bar;

class A {
    function f(DateTime $a, Bar $b) {
        return count($a) . PHP_EOL . \M_PI;
    }
}
"#,
        ),
        r#"<?php
namespace App;

use DateTime;
use function count;
use const PHP_EOL;
use Foo\Bar;

class A {
    function f(\DateTime $a, Bar $b) {
        return \count($a) . \PHP_EOL . \M_PI;
    }
}
"#
    );
}

#[test]
fn global_namespace_import_qualify_classes() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\GlobalNamespaceImportFixer"#,
            r#"{"import_classes": false}"#,
            r#"<?php
namespace App;

use DateTime;
use function count;
use const PHP_EOL;
use Foo\Bar;

class A {
    function f(DateTime $a, Bar $b) {
        return count($a) . PHP_EOL . \M_PI;
    }
}
"#,
        ),
        r#"<?php
namespace App;

use DateTime;
use function count;
use const PHP_EOL;
use Foo\Bar;

class A {
    function f(\DateTime $a, Bar $b) {
        return count($a) . PHP_EOL . \M_PI;
    }
}
"#
    );
}

#[test]
fn global_namespace_import_nothing() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\GlobalNamespaceImportFixer"#,
            r#"{"import_classes": null}"#,
            r#"<?php
namespace App;

use function strlen;

class A extends \Exception {
    function f(\DateTime $a) {
        return \count($a) + \M_PI + strlen($a) + \PHP_EOL . \json_encode(new \stdClass());
    }
}
"#,
        ),
        r#"<?php
namespace App;

use function strlen;

class A extends \Exception {
    function f(\DateTime $a) {
        return \count($a) + \M_PI + strlen($a) + \PHP_EOL . \json_encode(new \stdClass());
    }
}
"#
    );
}

#[test]
fn group_import_classy() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\GroupImportFixer"#,
            r#"{"group_types": ["classy"]}"#,
            r#"<?php
use Foo\Bar;
use Foo\Baz;
use function Foo\a;
use function Foo\b;
use const Foo\C;
use const Foo\D;
"#,
        ),
        r#"<?php
use Foo\{Bar, Baz};
use function Foo\a;
use function Foo\b;
use const Foo\C;
use const Foo\D;
"#
    );
}

#[test]
fn group_import_functions_and_constants() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\GroupImportFixer"#,
            r#"{"group_types": ["functions", "constants"]}"#,
            r#"<?php
use Foo\Bar;
use Foo\Baz;
use function Foo\a;
use function Foo\b;
use const Foo\C;
use const Foo\D;
"#,
        ),
        r#"<?php
use Foo\Bar;
use Foo\Baz;
use function Foo\{a, b};
use const Foo\{C, D};
"#
    );
}

#[test]
fn group_import_none() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\GroupImportFixer"#,
            r#"{"group_types": []}"#,
            r#"<?php
use Foo\Bar;
use Foo\Baz;
use function Foo\a;
use function Foo\b;
use const Foo\C;
use const Foo\D;
"#,
        ),
        r#"<?php
use Foo\Bar;
use Foo\Baz;
use function Foo\a;
use function Foo\b;
use const Foo\C;
use const Foo\D;
"#
    );
}

#[test]
fn single_import_per_statement_keeps_groups() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\SingleImportPerStatementFixer"#,
            r#"{"group_to_single_imports": false}"#,
            r#"<?php
use A, B;
use C\{D, E};
use function F\{g, h};
"#,
        ),
        r#"<?php
use A;
use B;
use C\{D, E};
use function F\{g, h};
"#
    );
}

#[test]
fn single_import_per_statement_splits_groups() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\SingleImportPerStatementFixer"#,
            r#"{"group_to_single_imports": true}"#,
            r#"<?php
use A, B;
use C\{D, E};
use function F\{g, h};
"#,
        ),
        r#"<?php
use A;
use B;
use C\D;
use C\E;
use function F\g;
use function F\h;
"#
    );
}

#[test]
fn declare_equal_normalize_single() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\DeclareEqualNormalizeFixer"#,
            r#"{"space": "single"}"#,
            r#"<?php
declare(strict_types=1);
declare(ticks  =  1, encoding= 'UTF-8');
"#,
        ),
        r#"<?php
declare(strict_types = 1);
declare(ticks = 1, encoding = 'UTF-8');
"#
    );
}

#[test]
fn declare_equal_normalize_none() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\DeclareEqualNormalizeFixer"#,
            r#"{"space": "none"}"#,
            r#"<?php
declare(strict_types = 1);
"#,
        ),
        r#"<?php
declare(strict_types=1);
"#
    );
}

#[test]
fn error_suppression_default_options() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\ErrorSuppressionFixer"#,
            r#"{"mute_deprecation_error": true}"#,
            r#"<?php
trigger_error("a", E_USER_DEPRECATED);
@trigger_error("b", E_USER_DEPRECATED);
$a = fopen($b, "r");
$c = @unlink($d);
$e = Foo($f);
\bar($g);
$h->i();
new J();
"#,
        ),
        r#"<?php
@trigger_error("a", E_USER_DEPRECATED);
@trigger_error("b", E_USER_DEPRECATED);
$a = fopen($b, "r");
$c = @unlink($d);
$e = Foo($f);
\bar($g);
$h->i();
new J();
"#
    );
}

#[test]
fn error_suppression_noise_remaining() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\ErrorSuppressionFixer"#,
            r#"{"mute_deprecation_error": false, "noise_remaining_usages": true}"#,
            r#"<?php
trigger_error("a", E_USER_DEPRECATED);
@trigger_error("b", E_USER_DEPRECATED);
$a = fopen($b, "r");
$c = @unlink($d);
$e = Foo($f);
\bar($g);
$h->i();
new J();
"#,
        ),
        r#"<?php
trigger_error("a", E_USER_DEPRECATED);
@trigger_error("b", E_USER_DEPRECATED);
$a = fopen($b, "r");
$c = unlink($d);
$e = Foo($f);
\bar($g);
$h->i();
new J();
"#
    );
}

#[test]
fn error_suppression_noise_remaining_exclude() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\ErrorSuppressionFixer"#,
            r#"{"noise_remaining_usages": true, "noise_remaining_usages_exclude": ["UNLINK", "trigger_error"]}"#,
            r#"<?php
trigger_error("a", E_USER_DEPRECATED);
@trigger_error("b", E_USER_DEPRECATED);
$a = fopen($b, "r");
$c = @unlink($d);
$e = Foo($f);
\bar($g);
$h->i();
new J();
"#,
        ),
        r#"<?php
@trigger_error("a", E_USER_DEPRECATED);
@trigger_error("b", E_USER_DEPRECATED);
$a = fopen($b, "r");
$c = @unlink($d);
$e = Foo($f);
\bar($g);
$h->i();
new J();
"#
    );
}

#[test]
fn error_suppression_nothing() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\ErrorSuppressionFixer"#,
            r#"{"mute_deprecation_error": false}"#,
            r#"<?php
trigger_error("a", E_USER_DEPRECATED);
@trigger_error("b", E_USER_DEPRECATED);
$a = fopen($b, "r");
$c = @unlink($d);
$e = Foo($f);
\bar($g);
$h->i();
new J();
"#,
        ),
        r#"<?php
trigger_error("a", E_USER_DEPRECATED);
@trigger_error("b", E_USER_DEPRECATED);
$a = fopen($b, "r");
$c = @unlink($d);
$e = Foo($f);
\bar($g);
$h->i();
new J();
"#
    );
}

#[test]
fn function_to_constant_get_class() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\FunctionToConstantFixer"#,
            r#"{"functions": ["get_class", "pi"]}"#,
            r#"<?php
class A {
    function f() {
        return [get_class(), get_class($this), get_called_class(), php_sapi_name(), phpversion(), pi()];
    }
}
"#,
        ),
        r#"<?php
class A {
    function f() {
        return [self::class, get_class($this), get_called_class(), php_sapi_name(), phpversion(), M_PI];
    }
}
"#
    );
}

#[test]
fn function_to_constant_get_class_this() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\FunctionToConstantFixer"#,
            r#"{"functions": ["get_class_this", "phpversion"]}"#,
            r#"<?php
class A {
    function f() {
        return [get_class(), get_class($this), get_called_class(), php_sapi_name(), phpversion(), pi()];
    }
}
"#,
        ),
        r#"<?php
class A {
    function f() {
        return [get_class(), static::class, get_called_class(), php_sapi_name(), PHP_VERSION, pi()];
    }
}
"#
    );
}

#[test]
fn function_to_constant_all() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\FunctionToConstantFixer"#,
            r#"{"functions": ["get_called_class", "get_class", "get_class_this", "php_sapi_name", "phpversion", "pi"]}"#,
            r#"<?php
class A {
    function f() {
        return [get_class(), get_class($this), get_called_class(), php_sapi_name(), phpversion(), pi()];
    }
}
"#,
        ),
        r#"<?php
class A {
    function f() {
        return [self::class, static::class, static::class, PHP_SAPI, PHP_VERSION, M_PI];
    }
}
"#
    );
}

#[test]
fn function_to_constant_none() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\FunctionToConstantFixer"#,
            r#"{"functions": []}"#,
            r#"<?php
class A {
    function f() {
        return [get_class(), get_class($this), get_called_class(), php_sapi_name(), phpversion(), pi()];
    }
}
"#,
        ),
        r#"<?php
class A {
    function f() {
        return [get_class(), get_class($this), get_called_class(), php_sapi_name(), phpversion(), pi()];
    }
}
"#
    );
}

#[test]
fn nullable_type_declaration_union() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\NullableTypeDeclarationFixer"#,
            r#"{"syntax": "union"}"#,
            r#"<?php
function a(?int $b, null|string $c, ?\Foo\Bar $d): ?array {}
class E { private ?F $g; }
"#,
        ),
        r#"<?php
function a(null|int $b, null|string $c, null|\Foo\Bar $d): null|array {}
class E { private null|F $g; }
"#
    );
}

#[test]
fn nullable_type_declaration_question_mark() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\NullableTypeDeclarationFixer"#,
            r#"{"syntax": "question_mark"}"#,
            r#"<?php
function a(?int $b, null|string $c, A|null $d): null|array {}
"#,
        ),
        r#"<?php
function a(?int $b, ?string $c, ?A $d): ?array {}
"#
    );
}

#[test]
fn single_space_around_construct_followed() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer"#,
            r#"{"constructs_followed_by_a_single_space": ["use", "function", "new", "yield_from"]}"#,
            r#"<?php
namespace  A;
use  function  a\b;
use  const  a\C;
abstract  class  D  extends  E  implements  F {
    use  G;
    public  static  function  h(?int  $i)  :  int {
        if  ($i  instanceof  J) { echo  1; } else  { return  new  K; }
        foreach ($a  as  $b) { yield  from  $c; }
        $f = function ()  use  ($g) { throw  $g; };
        $h = clone  $i;
        f(name:  1);
    }
}
"#,
        ),
        r#"<?php
namespace  A;
use function  a\b;
use const  a\C;
abstract  class  D  extends  E  implements  F {
    use  G;
    public  static  function h(?int  $i)  :  int {
        if  ($i  instanceof  J) { echo  1; } else  { return  new K; }
        foreach ($a as  $b) { yield from $c; }
        $f = function () use  ($g) { throw  $g; };
        $h = clone  $i;
        f(name:  1);
    }
}
"#
    );
}

#[test]
fn single_space_around_construct_preceded() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer"#,
            r#"{"constructs_preceded_by_a_single_space": ["as", "use_lambda"], "constructs_followed_by_a_single_space": [], "constructs_contain_a_single_space": []}"#,
            r#"<?php
namespace  A;
use  function  a\b;
use  const  a\C;
abstract  class  D  extends  E  implements  F {
    use  G;
    public  static  function  h(?int  $i)  :  int {
        if  ($i  instanceof  J) { echo  1; } else  { return  new  K; }
        foreach ($a  as  $b) { yield  from  $c; }
        $f = function ()  use  ($g) { throw  $g; };
        $h = clone  $i;
        f(name:  1);
    }
}
"#,
        ),
        r#"<?php
namespace  A;
use  function  a\b;
use  const  a\C;
abstract  class  D  extends  E  implements  F {
    use  G;
    public  static  function  h(?int  $i)  :  int {
        if  ($i  instanceof  J) { echo  1; } else  { return  new  K; }
        foreach ($a as  $b) { yield  from  $c; }
        $f = function () use  ($g) { throw  $g; };
        $h = clone  $i;
        f(name:  1);
    }
}
"#
    );
}

#[test]
fn single_space_around_construct_contain() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer"#,
            r#"{"constructs_contain_a_single_space": ["yield_from"], "constructs_followed_by_a_single_space": [], "constructs_preceded_by_a_single_space": []}"#,
            r#"<?php
namespace  A;
use  function  a\b;
use  const  a\C;
abstract  class  D  extends  E  implements  F {
    use  G;
    public  static  function  h(?int  $i)  :  int {
        if  ($i  instanceof  J) { echo  1; } else  { return  new  K; }
        foreach ($a  as  $b) { yield  from  $c; }
        $f = function ()  use  ($g) { throw  $g; };
        $h = clone  $i;
        f(name:  1);
    }
}
"#,
        ),
        r#"<?php
namespace  A;
use  function  a\b;
use  const  a\C;
abstract  class  D  extends  E  implements  F {
    use  G;
    public  static  function  h(?int  $i)  :  int {
        if  ($i  instanceof  J) { echo  1; } else  { return  new  K; }
        foreach ($a  as  $b) { yield from  $c; }
        $f = function ()  use  ($g) { throw  $g; };
        $h = clone  $i;
        f(name:  1);
    }
}
"#
    );
}

#[test]
fn single_space_around_construct_none() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer"#,
            r#"{"constructs_contain_a_single_space": [], "constructs_followed_by_a_single_space": [], "constructs_preceded_by_a_single_space": []}"#,
            r#"<?php
namespace  A;
use  function  a\b;
use  const  a\C;
abstract  class  D  extends  E  implements  F {
    use  G;
    public  static  function  h(?int  $i)  :  int {
        if  ($i  instanceof  J) { echo  1; } else  { return  new  K; }
        foreach ($a  as  $b) { yield  from  $c; }
        $f = function ()  use  ($g) { throw  $g; };
        $h = clone  $i;
        f(name:  1);
    }
}
"#,
        ),
        r#"<?php
namespace  A;
use  function  a\b;
use  const  a\C;
abstract  class  D  extends  E  implements  F {
    use  G;
    public  static  function  h(?int  $i)  :  int {
        if  ($i  instanceof  J) { echo  1; } else  { return  new  K; }
        foreach ($a  as  $b) { yield  from  $c; }
        $f = function ()  use  ($g) { throw  $g; };
        $h = clone  $i;
        f(name:  1);
    }
}
"#
    );
}

#[test]
fn single_space_around_construct_keywords() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\LanguageConstruct\SingleSpaceAroundConstructFixer"#,
            r#"{"constructs_followed_by_a_single_space": ["abstract", "class", "extends", "implements", "public", "static", "if", "else", "echo", "return", "instanceof", "throw", "clone", "named_argument", "type_colon", "use_trait", "function_import", "const_import", "namespace"]}"#,
            r#"<?php
namespace  A;
use  function  a\b;
use  const  a\C;
abstract  class  D  extends  E  implements  F {
    use  G;
    public  static  function  h(?int  $i)  :  int {
        if  ($i  instanceof  J) { echo  1; } else  { return  new  K; }
        foreach ($a  as  $b) { yield  from  $c; }
        $f = function ()  use  ($g) { throw  $g; };
        $h = clone  $i;
        f(name:  1);
    }
}
"#,
        ),
        r#"<?php
namespace A;
use  function a\b;
use  const a\C;
abstract class D  extends E  implements F {
    use G;
    public static function  h(?int  $i)  : int {
        if ($i  instanceof J) { echo 1; } else { return new  K; }
        foreach ($a as  $b) { yield from  $c; }
        $f = function () use  ($g) { throw $g; };
        $h = clone $i;
        f(name: 1);
    }
}
"#
    );
}

#[test]
fn list_syntax_long() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ListNotation\ListSyntaxFixer"#,
            r#"{"syntax": "long"}"#,
            r#"<?php
[$a, [$b, $c]] = $d;
list($e, list($f)) = $g;
foreach ($h as [$i, 'k' => [$j]]) {}
$l = [1, 2];
$m[0] = [$n] = $o;
"#,
        ),
        r#"<?php
list($a, list($b, $c)) = $d;
list($e, list($f)) = $g;
foreach ($h as list($i, 'k' => list($j))) {}
$l = [1, 2];
$m[0] = list($n) = $o;
"#
    );
}

#[test]
fn list_syntax_short() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ListNotation\ListSyntaxFixer"#,
            r#"{"syntax": "short"}"#,
            r#"<?php
[$a, [$b, $c]] = $d;
list($e, list($f)) = $g;
foreach ($h as [$i, 'k' => [$j]]) {}
$l = [1, 2];
$m[0] = [$n] = $o;
"#,
        ),
        r#"<?php
[$a, [$b, $c]] = $d;
[$e, [$f]] = $g;
foreach ($h as [$i, 'k' => [$j]]) {}
$l = [1, 2];
$m[0] = [$n] = $o;
"#
    );
}

#[test]
fn blank_lines_before_namespace_max() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\NamespaceNotation\BlankLinesBeforeNamespaceFixer"#,
            r#"{"min_line_breaks": 1, "max_line_breaks": 3}"#,
            r#"<?php




namespace A;
"#,
        ),
        r#"<?php


namespace A;
"#
    );
}

#[test]
fn blank_lines_before_namespace_min() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\NamespaceNotation\BlankLinesBeforeNamespaceFixer"#,
            r#"{"min_line_breaks": 3, "max_line_breaks": 5}"#,
            r#"<?php
namespace A;
"#,
        ),
        r#"<?php


namespace A;
"#
    );
}

#[test]
fn blank_lines_before_namespace_one() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\NamespaceNotation\BlankLinesBeforeNamespaceFixer"#,
            r#"{"min_line_breaks": 1, "max_line_breaks": 1}"#,
            r#"<?php declare(strict_types=1);

namespace A;
"#,
        ),
        r#"<?php declare(strict_types=1);
namespace A;
"#
    );
}

#[test]
fn blank_lines_before_namespace_zero() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\NamespaceNotation\BlankLinesBeforeNamespaceFixer"#,
            r#"{"min_line_breaks": 0, "max_line_breaks": 0}"#,
            r#"<?php declare(strict_types=1);

namespace A;
"#,
        ),
        r#"<?php declare(strict_types=1);

namespace A;
"#
    );
}

#[test]
fn new_expression_parentheses_use() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Operator\NewExpressionParenthesesFixer"#,
            r#"{"use_parentheses": true}"#,
            r#"<?php
$a = (new Foo())->bar();
$b = new Foo()->bar();
$c = new Foo()::BAZ;
$d = (new class {})->e();
$f = new Foo();
$g = new $h()->i;
"#,
        ),
        r#"<?php
$a = (new Foo())->bar();
$b = (new Foo())->bar();
$c = (new Foo())::BAZ;
$d = (new class {})->e();
$f = new Foo();
$g = (new $h())->i;
"#
    );
}

#[test]
fn new_expression_parentheses_drop() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Operator\NewExpressionParenthesesFixer"#,
            r#"{"use_parentheses": false}"#,
            r#"<?php
$a = (new Foo())->bar();
$b = new Foo()->bar();
$c = new Foo()::BAZ;
$d = (new class {})->e();
$f = new Foo();
$g = new $h()->i;
"#,
        ),
        r#"<?php
$a = new Foo()->bar();
$b = new Foo()->bar();
$c = new Foo()::BAZ;
$d = new class {}->e();
$f = new Foo();
$g = new $h()->i;
"#
    );
}

#[test]
fn no_useless_concat_operator_juggle() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Operator\NoUselessConcatOperatorFixer"#,
            r#"{"juggle_simple_strings": true}"#,
            r#"<?php
$a = 'a' . "b";
$b = "c" . 'd';
$c = 'e' . 'f';
$d = "g$h" . 'i';
$e = 'j\'k' . "l";
$f = "m" . "n" . 'o';
"#,
        ),
        r#"<?php
$a = "ab";
$b = "cd";
$c = 'ef';
$d = "g$h" . 'i';
$e = 'j\'k' . "l";
$f = "mno";
"#
    );
}

#[test]
fn no_useless_concat_operator_no_juggle() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Operator\NoUselessConcatOperatorFixer"#,
            r#"{"juggle_simple_strings": false}"#,
            r#"<?php
$a = 'a' . "b";
$b = "c" . 'd';
$c = 'e' . 'f';
$d = "g$h" . 'i';
$e = 'j\'k' . "l";
$f = "m" . "n" . 'o';
"#,
        ),
        r#"<?php
$a = 'a' . "b";
$b = "c" . 'd';
$c = 'ef';
$d = "g$h" . 'i';
$e = 'j\'k' . "l";
$f = "mn" . 'o';
"#
    );
}

#[test]
fn operator_linebreak_end() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Operator\OperatorLinebreakFixer"#,
            r#"{"position": "end"}"#,
            r#"<?php
$a = $b &&
    $c ||
    $d;
$e = $f
    + $g
    . $h;
$i = $j ?
    $k :
    $l;
$m = $n
    and $o;
$p = $q
    ?: $r;
"#,
        ),
        r#"<?php
$a = $b &&
    $c ||
    $d;
$e = $f +
    $g .
    $h;
$i = $j ?
    $k :
    $l;
$m = $n and
    $o;
$p = $q ?:
    $r;
"#
    );
}

#[test]
fn operator_linebreak_beginning() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Operator\OperatorLinebreakFixer"#,
            r#"{"position": "beginning"}"#,
            r#"<?php
$a = $b &&
    $c ||
    $d;
$e = $f
    + $g
    . $h;
$i = $j ?
    $k :
    $l;
$m = $n
    and $o;
$p = $q
    ?: $r;
"#,
        ),
        r#"<?php
$a = $b
    && $c
    || $d;
$e = $f
    + $g
    . $h;
$i = $j
    ? $k
    : $l;
$m = $n
    and $o;
$p = $q
    ?: $r;
"#
    );
}

#[test]
fn operator_linebreak_only_booleans() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Operator\OperatorLinebreakFixer"#,
            r#"{"only_booleans": true}"#,
            r#"<?php
$a = $b &&
    $c ||
    $d;
$e = $f
    + $g
    . $h;
$i = $j ?
    $k :
    $l;
$m = $n
    and $o;
$p = $q
    ?: $r;
"#,
        ),
        r#"<?php
$a = $b
    && $c
    || $d;
$e = $f
    + $g
    . $h;
$i = $j ?
    $k :
    $l;
$m = $n
    and $o;
$p = $q
    ?: $r;
"#
    );
}

#[test]
fn operator_linebreak_only_booleans_end() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Operator\OperatorLinebreakFixer"#,
            r#"{"only_booleans": true, "position": "end"}"#,
            r#"<?php
$a = $b &&
    $c ||
    $d;
$e = $f
    + $g
    . $h;
$i = $j ?
    $k :
    $l;
$m = $n
    and $o;
$p = $q
    ?: $r;
"#,
        ),
        r#"<?php
$a = $b &&
    $c ||
    $d;
$e = $f
    + $g
    . $h;
$i = $j ?
    $k :
    $l;
$m = $n and
    $o;
$p = $q
    ?: $r;
"#
    );
}

#[test]
fn echo_tag_syntax_short() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpTag\EchoTagSyntaxFixer"#,
            r#"{"format": "short"}"#,
            r#"<?= $a ?>
<?php echo $b ?>
<?php print $c; ?>
<?php echo $d; echo $e; ?>
<?=$f?>
<?php
// comment
echo $g ?>
"#,
        ),
        r#"<?= $a ?>
<?= $b ?>
<?= $c; ?>
<?php echo $d; echo $e; ?>
<?=$f?>
<?=// comment
 $g ?>
"#
    );
}

#[test]
fn echo_tag_syntax_short_complex() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpTag\EchoTagSyntaxFixer"#,
            r#"{"format": "short", "shorten_simple_statements_only": false}"#,
            r#"<?= $a ?>
<?php echo $b ?>
<?php print $c; ?>
<?php echo $d; echo $e; ?>
<?=$f?>
<?php
// comment
echo $g ?>
"#,
        ),
        r#"<?= $a ?>
<?= $b ?>
<?= $c; ?>
<?= $d; echo $e; ?>
<?=$f?>
<?=// comment
 $g ?>
"#
    );
}

#[test]
fn echo_tag_syntax_long_print() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpTag\EchoTagSyntaxFixer"#,
            r#"{"format": "long", "long_function": "print"}"#,
            r#"<?= $a ?>
<?php echo $b ?>
<?php print $c; ?>
<?php echo $d; echo $e; ?>
<?=$f?>
<?php
// comment
echo $g ?>
"#,
        ),
        r#"<?php print $a ?>
<?php echo $b ?>
<?php print $c; ?>
<?php echo $d; echo $e; ?>
<?php print $f?>
<?php
// comment
echo $g ?>
"#
    );
}

#[test]
fn echo_tag_syntax_long_echo() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpTag\EchoTagSyntaxFixer"#,
            r#"{"format": "long", "long_function": "echo"}"#,
            r#"<?= $a ?>
<?php echo $b ?>
<?php print $c; ?>
<?php echo $d; echo $e; ?>
<?=$f?>
<?php
// comment
echo $g ?>
"#,
        ),
        r#"<?php echo $a ?>
<?php echo $b ?>
<?php print $c; ?>
<?php echo $d; echo $e; ?>
<?php echo $f?>
<?php
// comment
echo $g ?>
"#
    );
}

#[test]
fn php_unit_attributes_keep_annotations() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitAttributesFixer"#,
            r#"{"keep_annotations": true}"#,
            r#"<?php
/**
 * @covers \Foo
 * @group a
 */
class FooTest extends \PHPUnit\Framework\TestCase {
    /**
     * @dataProvider provideCases
     * @test
     */
    public function foo() {}
}
"#,
        ),
        r#"<?php
/**
 * @covers \Foo
 * @group a
 */
#[\PHPUnit\Framework\Attributes\CoversClass(\Foo::class)]
#[\PHPUnit\Framework\Attributes\Group('a')]
class FooTest extends \PHPUnit\Framework\TestCase {
    /**
     * @dataProvider provideCases
     * @test
     */
    #[\PHPUnit\Framework\Attributes\DataProvider('provideCases')]
    #[\PHPUnit\Framework\Attributes\Test]
    public function foo() {}
}
"#
    );
}

#[test]
fn php_unit_attributes_drop_annotations() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitAttributesFixer"#,
            r#"{"keep_annotations": false}"#,
            r#"<?php
/**
 * @covers \Foo
 * @group a
 */
class FooTest extends \PHPUnit\Framework\TestCase {
    /**
     * @dataProvider provideCases
     * @test
     */
    public function foo() {}
}
"#,
        ),
        r#"<?php
/**
 */
#[\PHPUnit\Framework\Attributes\CoversClass(\Foo::class)]
#[\PHPUnit\Framework\Attributes\Group('a')]
class FooTest extends \PHPUnit\Framework\TestCase {
    /**
     */
    #[\PHPUnit\Framework\Attributes\DataProvider('provideCases')]
    #[\PHPUnit\Framework\Attributes\Test]
    public function foo() {}
}
"#
    );
}

#[test]
fn php_unit_construct_assertions() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitConstructFixer"#,
            r#"{"assertions": ["assertSame", "assertNotEquals"]}"#,
            r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase {
    public function testFoo() {
        $this->assertSame(true, $a);
        $this->assertEquals(null, $b);
        $this->assertNotSame(false, $c);
        $this->assertNotEquals(null, $d);
    }
}
"#,
        ),
        r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase {
    public function testFoo() {
        $this->assertTrue($a);
        $this->assertEquals(null, $b);
        $this->assertNotSame(false, $c);
        $this->assertNotNull($d);
    }
}
"#
    );
}

#[test]
fn php_unit_construct_no_assertions() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitConstructFixer"#,
            r#"{"assertions": []}"#,
            r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase {
    public function testFoo() {
        $this->assertSame(true, $a);
        $this->assertEquals(null, $b);
        $this->assertNotSame(false, $c);
        $this->assertNotEquals(null, $d);
    }
}
"#,
        ),
        r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase {
    public function testFoo() {
        $this->assertSame(true, $a);
        $this->assertEquals(null, $b);
        $this->assertNotSame(false, $c);
        $this->assertNotEquals(null, $d);
    }
}
"#
    );
}

#[test]
fn php_unit_data_provider_method_order_before() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderMethodOrderFixer"#,
            r#"{"placement": "before"}"#,
            r#"<?php
class FooTest extends TestCase {
    public function provideB() {}
    /** @dataProvider provideA */
    public function testA() {}
    /** @dataProvider provideB */
    public function testB() {}
    public function provideA() {}
}
"#,
        ),
        r#"<?php
class FooTest extends TestCase {
    public function provideA() {}
    /** @dataProvider provideA */
    public function testA() {}
    public function provideB() {}
    /** @dataProvider provideB */
    public function testB() {}
}
"#
    );
}

#[test]
fn php_unit_data_provider_method_order_after() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderMethodOrderFixer"#,
            r#"{"placement": "after"}"#,
            r#"<?php
class FooTest extends TestCase {
    public function provideB() {}
    /** @dataProvider provideA */
    public function testA() {}
    /** @dataProvider provideB */
    public function testB() {}
    public function provideA() {}
}
"#,
        ),
        r#"<?php
class FooTest extends TestCase {
    /** @dataProvider provideA */
    public function testA() {}
    public function provideA() {}
    /** @dataProvider provideB */
    public function testB() {}
    public function provideB() {}
}
"#
    );
}

#[test]
fn php_unit_data_provider_name_prefix_suffix() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderNameFixer"#,
            r#"{"prefix": "data_", "suffix": "Provider"}"#,
            r#"<?php
class FooTest extends TestCase {
    /** @dataProvider dataA */
    public function testFoo() {}
    public function dataA() {}
    /** @dataProvider dataB */
    public function test_bar_baz() {}
    public function dataB() {}
}
"#,
        ),
        r#"<?php
class FooTest extends TestCase {
    /** @dataProvider data_FooProvider */
    public function testFoo() {}
    public function data_FooProvider() {}
    /** @dataProvider data_bar_bazProvider */
    public function test_bar_baz() {}
    public function data_bar_bazProvider() {}
}
"#
    );
}

#[test]
fn php_unit_data_provider_name_no_prefix() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderNameFixer"#,
            r#"{"prefix": "", "suffix": "Data"}"#,
            r#"<?php
class FooTest extends TestCase {
    /** @dataProvider dataA */
    public function testFoo() {}
    public function dataA() {}
    /** @dataProvider dataB */
    public function test_bar_baz() {}
    public function dataB() {}
}
"#,
        ),
        r#"<?php
class FooTest extends TestCase {
    /** @dataProvider fooData */
    public function testFoo() {}
    public function fooData() {}
    /** @dataProvider bar_bazData */
    public function test_bar_baz() {}
    public function bar_bazData() {}
}
"#
    );
}

#[test]
fn php_unit_data_provider_name_defaults() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderNameFixer"#,
            r#"{"prefix": "provide"}"#,
            r#"<?php
class FooTest extends TestCase {
    /** @dataProvider dataA */
    public function testFoo() {}
    public function dataA() {}
    /** @dataProvider dataB */
    public function test_bar_baz() {}
    public function dataB() {}
}
"#,
        ),
        r#"<?php
class FooTest extends TestCase {
    /** @dataProvider provideFooCases */
    public function testFoo() {}
    public function provideFooCases() {}
    /** @dataProvider provideBar_bazCases */
    public function test_bar_baz() {}
    public function provideBar_bazCases() {}
}
"#
    );
}

#[test]
fn php_unit_data_provider_static_force() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderStaticFixer"#,
            r#"{"force": true}"#,
            r#"<?php
class FooTest extends TestCase {
    /** @dataProvider provideA */
    public function testA() {}
    public function provideA() { return [[1]]; }
    /** @dataProvider provideB */
    public function testB() {}
    public function provideB() { return [[$this->a]]; }
}
"#,
        ),
        r#"<?php
class FooTest extends TestCase {
    /** @dataProvider provideA */
    public function testA() {}
    public static function provideA() { return [[1]]; }
    /** @dataProvider provideB */
    public function testB() {}
    public static function provideB() { return [[$this->a]]; }
}
"#
    );
}

#[test]
fn php_unit_data_provider_static_no_force() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDataProviderStaticFixer"#,
            r#"{"force": false}"#,
            r#"<?php
class FooTest extends TestCase {
    /** @dataProvider provideA */
    public function testA() {}
    public function provideA() { return [[1]]; }
    /** @dataProvider provideB */
    public function testB() {}
    public function provideB() { return [[$this->a]]; }
}
"#,
        ),
        r#"<?php
class FooTest extends TestCase {
    /** @dataProvider provideA */
    public function testA() {}
    public static function provideA() { return [[1]]; }
    /** @dataProvider provideB */
    public function testB() {}
    public function provideB() { return [[$this->a]]; }
}
"#
    );
}

#[test]
fn php_unit_dedicate_assert_target() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertFixer"#,
            r#"{"target": "3.0"}"#,
            r#"<?php
class FooTest extends TestCase {
    public function testFoo() {
        $this->assertTrue(is_array($a));
        $this->assertInternalType("array", $b);
        $this->assertSame(1, count($c));
    }
}
"#,
        ),
        r#"<?php
class FooTest extends TestCase {
    public function testFoo() {
        $this->assertInternalType('array', $a);
        $this->assertInternalType("array", $b);
        $this->assertCount(1, $c);
    }
}
"#
    );
}

#[test]
fn php_unit_dedicate_assert_internal_type_target() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitDedicateAssertInternalTypeFixer"#,
            r#"{"target": "7.5"}"#,
            r#"<?php
class FooTest extends TestCase {
    public function testFoo() {
        $this->assertTrue(is_array($a));
        $this->assertInternalType("array", $b);
        $this->assertSame(1, count($c));
    }
}
"#,
        ),
        r#"<?php
class FooTest extends TestCase {
    public function testFoo() {
        $this->assertTrue(is_array($a));
        $this->assertIsArray($b);
        $this->assertSame(1, count($c));
    }
}
"#
    );
}

#[test]
fn php_unit_internal_class_abstract() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitInternalClassFixer"#,
            r#"{"types": ["abstract"]}"#,
            r#"<?php
class ATest extends TestCase {}
final class BTest extends TestCase {}
abstract class CTest extends TestCase {}
"#,
        ),
        r#"<?php
class ATest extends TestCase {}
final class BTest extends TestCase {}
/**
 * @internal
 */
abstract class CTest extends TestCase {}
"#
    );
}

#[test]
fn php_unit_internal_class_normal() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitInternalClassFixer"#,
            r#"{"types": ["normal"]}"#,
            r#"<?php
class ATest extends TestCase {}
final class BTest extends TestCase {}
abstract class CTest extends TestCase {}
"#,
        ),
        r#"<?php

/**
 * @internal
 */
class ATest extends TestCase {}
final class BTest extends TestCase {}
abstract class CTest extends TestCase {}
"#
    );
}

#[test]
fn php_unit_internal_class_none() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitInternalClassFixer"#,
            r#"{"types": []}"#,
            r#"<?php
class ATest extends TestCase {}
final class BTest extends TestCase {}
abstract class CTest extends TestCase {}
"#,
        ),
        r#"<?php
class ATest extends TestCase {}
final class BTest extends TestCase {}
abstract class CTest extends TestCase {}
"#
    );
}

#[test]
fn php_unit_mock_target_5_4() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitMockFixer"#,
            r#"{"target": "5.4"}"#,
            r#"<?php
class FooTest extends TestCase {
    public function testFoo() {
        $this->getMock("Foo");
        $this->getMock("Foo", ["a"]);
        $this->getMockWithoutInvokingTheOriginalConstructor("Foo");
    }
}
"#,
        ),
        r#"<?php
class FooTest extends TestCase {
    public function testFoo() {
        $this->createMock("Foo");
        $this->getMock("Foo", ["a"]);
        $this->createMock("Foo");
    }
}
"#
    );
}

#[test]
fn php_unit_mock_target_5_5() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitMockFixer"#,
            r#"{"target": "5.5"}"#,
            r#"<?php
class FooTest extends TestCase {
    public function testFoo() {
        $this->getMock("Foo");
        $this->getMock("Foo", ["a"]);
        $this->getMockWithoutInvokingTheOriginalConstructor("Foo");
    }
}
"#,
        ),
        r#"<?php
class FooTest extends TestCase {
    public function testFoo() {
        $this->createMock("Foo");
        $this->createPartialMock("Foo", ["a"]);
        $this->createMock("Foo");
    }
}
"#
    );
}

#[test]
fn php_unit_namespaced_target_4_8() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitNamespacedFixer"#,
            r#"{"target": "4.8"}"#,
            r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase {
    public function testSomething() {
        PHPUnit_Framework_Assert::assertTrue(true);
        new PHPUnit_Framework_Constraint_IsTrue();
        new PHPUnit_Framework_Error();
    }
}
"#,
        ),
        r#"<?php
final class MyTest extends \PHPUnit\Framework\TestCase {
    public function testSomething() {
        PHPUnit_Framework_Assert::assertTrue(true);
        new PHPUnit_Framework_Constraint_IsTrue();
        new PHPUnit_Framework_Error();
    }
}
"#
    );
}

#[test]
fn php_unit_namespaced_target_5_7() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitNamespacedFixer"#,
            r#"{"target": "5.7"}"#,
            r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase {
    public function testSomething() {
        PHPUnit_Framework_Assert::assertTrue(true);
        new PHPUnit_Framework_Constraint_IsTrue();
        new PHPUnit_Framework_Error();
    }
}
"#,
        ),
        r#"<?php
final class MyTest extends \PHPUnit\Framework\TestCase {
    public function testSomething() {
        PHPUnit\Framework\Assert::assertTrue(true);
        new PHPUnit_Framework_Constraint_IsTrue();
        new PHPUnit_Framework_Error();
    }
}
"#
    );
}

#[test]
fn php_unit_namespaced_target_6_0() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitNamespacedFixer"#,
            r#"{"target": "6.0"}"#,
            r#"<?php
final class MyTest extends \PHPUnit_Framework_TestCase {
    public function testSomething() {
        PHPUnit_Framework_Assert::assertTrue(true);
        new PHPUnit_Framework_Constraint_IsTrue();
        new PHPUnit_Framework_Error();
    }
}
"#,
        ),
        r#"<?php
final class MyTest extends \PHPUnit\Framework\TestCase {
    public function testSomething() {
        PHPUnit\Framework\Assert::assertTrue(true);
        new PHPUnit\Framework\Constraint\IsTrue();
        new PHPUnit\Framework\Error\Error();
    }
}
"#
    );
}
