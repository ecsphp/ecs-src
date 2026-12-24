//! Options of the Slevomat class sniffs; the expected code comes
//! from blink.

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
fn class_member_spacing_no_lines() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassMemberSpacingSniff"#,
            r#"{"linesCountBetweenMembers": 0}"#,
            r#"<?php
class A
{
    use T;
    const A = 1;


    public $a;
    public $b; // note
    public function a() {}



    public function b() {}
    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{
    use T;
    const A = 1;
    public $a;
    public $b; // note
    public function a() {}



    public function b() {}
    const B = 2;
}
"#
    );
}

#[test]
fn class_member_spacing_two_lines() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassMemberSpacingSniff"#,
            r#"{"linesCountBetweenMembers": 2}"#,
            r#"<?php
class A
{
    use T;
    const A = 1;


    public $a;
    public $b; // note
    public function a() {}



    public function b() {}
    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{
    use T;


    const A = 1;


    public $a;
    public $b; // note


    public function a() {}



    public function b() {}


    const B = 2;
}
"#
    );
}

#[test]
fn class_member_spacing_numeric_string() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassMemberSpacingSniff"#,
            r#"{"linesCountBetweenMembers": "3"}"#,
            r#"<?php
class A
{
    use T;
    const A = 1;


    public $a;
    public $b; // note
    public function a() {}



    public function b() {}
    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{
    use T;



    const A = 1;



    public $a;
    public $b; // note



    public function a() {}



    public function b() {}



    const B = 2;
}
"#
    );
}

#[test]
fn class_member_spacing_default_count() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassMemberSpacingSniff"#,
            r#"{"linesCountBetweenMembers": 1}"#,
            r#"<?php
class A
{
    use T;
    const A = 1;


    public $a;
    public $b; // note
    public function a() {}



    public function b() {}
    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{
    use T;

    const A = 1;

    public $a;
    public $b; // note

    public function a() {}



    public function b() {}

    const B = 2;
}
"#
    );
}

#[test]
fn method_spacing_no_lines() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\MethodSpacingSniff"#,
            r#"{"minLinesCount": 0, "maxLinesCount": 0}"#,
            r#"<?php
class A
{
    public function a() {}
    public function b() {}

    public function c() {}


    /** Doc */
    public function d() {}



    #[Attr]
    public function e() {} public function f() {}
}
"#,
        ),
        r#"<?php
class A
{
    public function a() {}
    public function b() {}
    public function c() {}
    /** Doc */
    public function d() {}
    #[Attr]
    public function e() {}
	public function f() {}
}
"#
    );
}

#[test]
fn method_spacing_min_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\MethodSpacingSniff"#,
            r#"{"minLinesCount": 0}"#,
            r#"<?php
class A
{
    public function a() {}
    public function b() {}

    public function c() {}


    /** Doc */
    public function d() {}



    #[Attr]
    public function e() {} public function f() {}
}
"#,
        ),
        r#"<?php
class A
{
    public function a() {}
    public function b() {}

    public function c() {}

    /** Doc */
    public function d() {}

    #[Attr]
    public function e() {}
	public function f() {}
}
"#
    );
}

#[test]
fn method_spacing_max_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\MethodSpacingSniff"#,
            r#"{"maxLinesCount": 2}"#,
            r#"<?php
class A
{
    public function a() {}
    public function b() {}

    public function c() {}


    /** Doc */
    public function d() {}



    #[Attr]
    public function e() {} public function f() {}
}
"#,
        ),
        r#"<?php
class A
{
    public function a() {}

    public function b() {}

    public function c() {}


    /** Doc */
    public function d() {}


    #[Attr]
    public function e() {}

	public function f() {}
}
"#
    );
}

#[test]
fn method_spacing_two_to_three() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\MethodSpacingSniff"#,
            r#"{"minLinesCount": 2, "maxLinesCount": 3}"#,
            r#"<?php
class A
{
    public function a() {}
    public function b() {}

    public function c() {}


    /** Doc */
    public function d() {}



    #[Attr]
    public function e() {} public function f() {}
}
"#,
        ),
        r#"<?php
class A
{
    public function a() {}


    public function b() {}


    public function c() {}


    /** Doc */
    public function d() {}



    #[Attr]
    public function e() {}


	public function f() {}
}
"#
    );
}

#[test]
fn method_spacing_numeric_strings() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\MethodSpacingSniff"#,
            r#"{"minLinesCount": "2", "maxLinesCount": "2"}"#,
            r#"<?php
class A
{
    public function a() {}
    public function b() {}

    public function c() {}


    /** Doc */
    public function d() {}



    #[Attr]
    public function e() {} public function f() {}
}
"#,
        ),
        r#"<?php
class A
{
    public function a() {}


    public function b() {}


    public function c() {}


    /** Doc */
    public function d() {}


    #[Attr]
    public function e() {}


	public function f() {}
}
"#
    );
}

#[test]
fn readonly_class_disabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ReadonlyClassSniff"#,
            r#"{"enable": false}"#,
            r#"<?php
final class A
{
    public function __construct(private readonly int $a) {}
}
class B
{
    private readonly int $b;
}
final class C
{
    use T;
    private readonly int $c;
}
class D
{
    use T;
    public readonly int $d;
}
abstract class E
{
    public readonly int $e;
}
"#,
        ),
        r#"<?php
final class A
{
    public function __construct(private readonly int $a) {}
}
class B
{
    private readonly int $b;
}
final class C
{
    use T;
    private readonly int $c;
}
class D
{
    use T;
    public readonly int $d;
}
abstract class E
{
    public readonly int $e;
}
"#
    );
}

#[test]
fn readonly_class_enabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ReadonlyClassSniff"#,
            r#"{"enable": true}"#,
            r#"<?php
final class A
{
    public function __construct(private readonly int $a) {}
}
class B
{
    private readonly int $b;
}
final class C
{
    use T;
    private readonly int $c;
}
class D
{
    use T;
    public readonly int $d;
}
abstract class E
{
    public readonly int $e;
}
"#,
        ),
        r#"<?php
final readonly class A
{
    public function __construct(private int $a) {}
}
class B
{
    private readonly int $b;
}
final class C
{
    use T;
    private readonly int $c;
}
class D
{
    use T;
    public readonly int $d;
}
abstract class E
{
    public readonly int $e;
}
"#
    );
}

#[test]
fn readonly_class_non_final() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ReadonlyClassSniff"#,
            r#"{"allowNonFinalClasses": true}"#,
            r#"<?php
final class A
{
    public function __construct(private readonly int $a) {}
}
class B
{
    private readonly int $b;
}
final class C
{
    use T;
    private readonly int $c;
}
class D
{
    use T;
    public readonly int $d;
}
abstract class E
{
    public readonly int $e;
}
"#,
        ),
        r#"<?php
final readonly class A
{
    public function __construct(private int $a) {}
}
readonly class B
{
    private int $b;
}
final class C
{
    use T;
    private readonly int $c;
}
class D
{
    use T;
    public readonly int $d;
}
abstract class E
{
    public readonly int $e;
}
"#
    );
}

#[test]
fn readonly_class_ignore_traits() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ReadonlyClassSniff"#,
            r#"{"ignoreTraits": true}"#,
            r#"<?php
final class A
{
    public function __construct(private readonly int $a) {}
}
class B
{
    private readonly int $b;
}
final class C
{
    use T;
    private readonly int $c;
}
class D
{
    use T;
    public readonly int $d;
}
abstract class E
{
    public readonly int $e;
}
"#,
        ),
        r#"<?php
final readonly class A
{
    public function __construct(private int $a) {}
}
class B
{
    private readonly int $b;
}
final readonly class C
{
    use T;
    private int $c;
}
class D
{
    use T;
    public readonly int $d;
}
abstract class E
{
    public readonly int $e;
}
"#
    );
}

#[test]
fn readonly_class_non_final_ignore_traits() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ReadonlyClassSniff"#,
            r#"{"allowNonFinalClasses": true, "ignoreTraits": true}"#,
            r#"<?php
final class A
{
    public function __construct(private readonly int $a) {}
}
class B
{
    private readonly int $b;
}
final class C
{
    use T;
    private readonly int $c;
}
class D
{
    use T;
    public readonly int $d;
}
abstract class E
{
    public readonly int $e;
}
"#,
        ),
        r#"<?php
final readonly class A
{
    public function __construct(private int $a) {}
}
readonly class B
{
    private int $b;
}
final readonly class C
{
    use T;
    private int $c;
}
readonly class D
{
    use T;
    public int $d;
}
abstract class E
{
    public readonly int $e;
}
"#
    );
}

#[test]
fn constant_spacing_with_comment() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff"#,
            r#"{"minLinesCountBeforeWithComment": 0, "maxLinesCountBeforeWithComment": 0}"#,
            r#"<?php
class A
{
    const A = 1;
    const B = 2;


    const C = [
        1,
    ];
    const D = 4;
    /** Doc */
    const E = 5;

    // comment
    const F = 6;



    #[Attr]
    const G = 7;
}
"#,
        ),
        r#"<?php
class A
{
    const A = 1;
    const B = 2;

    const C = [
        1,
    ];
    const D = 4;
    /** Doc */
    const E = 5;
    // comment
    const F = 6;
    #[Attr]
    const G = 7;
}
"#
    );
}

#[test]
fn property_spacing_with_comment() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertySpacingSniff"#,
            r#"{"minLinesCountBeforeWithComment": 0, "maxLinesCountBeforeWithComment": 0}"#,
            r#"<?php
class A
{
    public $a;
    public $b;


    public $c = [
        1,
    ];
    public $d;
    /** Doc */
    public $e;

    // comment
    public $f;



    #[Attr]
    public $g;
}
"#,
        ),
        r#"<?php
class A
{
    public $a;
    public $b;

    public $c = [
        1,
    ];
    public $d;
    /** Doc */
    public $e;
    // comment
    public $f;
    #[Attr]
    public $g;
}
"#
    );
}

#[test]
fn enum_case_spacing_with_comment() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EnumCaseSpacingSniff"#,
            r#"{"minLinesCountBeforeWithComment": 0, "maxLinesCountBeforeWithComment": 0}"#,
            r#"<?php
enum A
{
    case A;
    case B;


    case C;
    /** Doc */
    case D;

    // comment
    case E;



    #[Attr]
    case F;
}
"#,
        ),
        r#"<?php
enum A
{
    case A;
    case B;

    case C;
    /** Doc */
    case D;
    // comment
    case E;
    #[Attr]
    case F;
}
"#
    );
}

#[test]
fn constant_spacing_with_comment_two() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff"#,
            r#"{"minLinesCountBeforeWithComment": 2, "maxLinesCountBeforeWithComment": 2}"#,
            r#"<?php
class A
{
    const A = 1;
    const B = 2;


    const C = [
        1,
    ];
    const D = 4;
    /** Doc */
    const E = 5;

    // comment
    const F = 6;



    #[Attr]
    const G = 7;
}
"#,
        ),
        r#"<?php
class A
{
    const A = 1;
    const B = 2;

    const C = [
        1,
    ];
    const D = 4;


    /** Doc */
    const E = 5;


    // comment
    const F = 6;


    #[Attr]
    const G = 7;
}
"#
    );
}

#[test]
fn property_spacing_with_comment_two() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertySpacingSniff"#,
            r#"{"minLinesCountBeforeWithComment": 2, "maxLinesCountBeforeWithComment": 2}"#,
            r#"<?php
class A
{
    public $a;
    public $b;


    public $c = [
        1,
    ];
    public $d;
    /** Doc */
    public $e;

    // comment
    public $f;



    #[Attr]
    public $g;
}
"#,
        ),
        r#"<?php
class A
{
    public $a;
    public $b;

    public $c = [
        1,
    ];
    public $d;


    /** Doc */
    public $e;


    // comment
    public $f;


    #[Attr]
    public $g;
}
"#
    );
}

#[test]
fn enum_case_spacing_with_comment_two() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EnumCaseSpacingSniff"#,
            r#"{"minLinesCountBeforeWithComment": 2, "maxLinesCountBeforeWithComment": 2}"#,
            r#"<?php
enum A
{
    case A;
    case B;


    case C;
    /** Doc */
    case D;

    // comment
    case E;



    #[Attr]
    case F;
}
"#,
        ),
        r#"<?php
enum A
{
    case A;
    case B;

    case C;


    /** Doc */
    case D;


    // comment
    case E;


    #[Attr]
    case F;
}
"#
    );
}

#[test]
fn constant_spacing_without_comment_none() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff"#,
            r#"{"minLinesCountBeforeWithoutComment": 0, "maxLinesCountBeforeWithoutComment": 0}"#,
            r#"<?php
class A
{
    const A = 1;
    const B = 2;


    const C = [
        1,
    ];
    const D = 4;
    /** Doc */
    const E = 5;

    // comment
    const F = 6;



    #[Attr]
    const G = 7;
}
"#,
        ),
        r#"<?php
class A
{
    const A = 1;
    const B = 2;
    const C = [
        1,
    ];
    const D = 4;

    /** Doc */
    const E = 5;

    // comment
    const F = 6;

    #[Attr]
    const G = 7;
}
"#
    );
}

#[test]
fn property_spacing_without_comment_none() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertySpacingSniff"#,
            r#"{"minLinesCountBeforeWithoutComment": 0, "maxLinesCountBeforeWithoutComment": 0}"#,
            r#"<?php
class A
{
    public $a;
    public $b;


    public $c = [
        1,
    ];
    public $d;
    /** Doc */
    public $e;

    // comment
    public $f;



    #[Attr]
    public $g;
}
"#,
        ),
        r#"<?php
class A
{
    public $a;
    public $b;
    public $c = [
        1,
    ];
    public $d;

    /** Doc */
    public $e;

    // comment
    public $f;

    #[Attr]
    public $g;
}
"#
    );
}

#[test]
fn enum_case_spacing_without_comment_none() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EnumCaseSpacingSniff"#,
            r#"{"minLinesCountBeforeWithoutComment": 0, "maxLinesCountBeforeWithoutComment": 0}"#,
            r#"<?php
enum A
{
    case A;
    case B;


    case C;
    /** Doc */
    case D;

    // comment
    case E;



    #[Attr]
    case F;
}
"#,
        ),
        r#"<?php
enum A
{
    case A;
    case B;
    case C;

    /** Doc */
    case D;

    // comment
    case E;

    #[Attr]
    case F;
}
"#
    );
}

#[test]
fn constant_spacing_without_comment_one_to_two() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff"#,
            r#"{"minLinesCountBeforeWithoutComment": 1, "maxLinesCountBeforeWithoutComment": 2}"#,
            r#"<?php
class A
{
    const A = 1;
    const B = 2;


    const C = [
        1,
    ];
    const D = 4;
    /** Doc */
    const E = 5;

    // comment
    const F = 6;



    #[Attr]
    const G = 7;
}
"#,
        ),
        r#"<?php
class A
{
    const A = 1;

    const B = 2;


    const C = [
        1,
    ];

    const D = 4;

    /** Doc */
    const E = 5;

    // comment
    const F = 6;

    #[Attr]
    const G = 7;
}
"#
    );
}

#[test]
fn property_spacing_without_comment_one_to_two() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertySpacingSniff"#,
            r#"{"minLinesCountBeforeWithoutComment": 1, "maxLinesCountBeforeWithoutComment": 2}"#,
            r#"<?php
class A
{
    public $a;
    public $b;


    public $c = [
        1,
    ];
    public $d;
    /** Doc */
    public $e;

    // comment
    public $f;



    #[Attr]
    public $g;
}
"#,
        ),
        r#"<?php
class A
{
    public $a;

    public $b;


    public $c = [
        1,
    ];

    public $d;

    /** Doc */
    public $e;

    // comment
    public $f;

    #[Attr]
    public $g;
}
"#
    );
}

#[test]
fn enum_case_spacing_without_comment_one_to_two() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EnumCaseSpacingSniff"#,
            r#"{"minLinesCountBeforeWithoutComment": 1, "maxLinesCountBeforeWithoutComment": 2}"#,
            r#"<?php
enum A
{
    case A;
    case B;


    case C;
    /** Doc */
    case D;

    // comment
    case E;



    #[Attr]
    case F;
}
"#,
        ),
        r#"<?php
enum A
{
    case A;

    case B;


    case C;

    /** Doc */
    case D;

    // comment
    case E;

    #[Attr]
    case F;
}
"#
    );
}

#[test]
fn constant_spacing_multiline() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff"#,
            r#"{"minLinesCountBeforeMultiline": 2, "maxLinesCountBeforeMultiline": 2}"#,
            r#"<?php
class A
{
    const A = 1;
    const B = 2;


    const C = [
        1,
    ];
    const D = 4;
    /** Doc */
    const E = 5;

    // comment
    const F = 6;



    #[Attr]
    const G = 7;
}
"#,
        ),
        r#"<?php
class A
{
    const A = 1;
    const B = 2;

    const C = [
        1,
    ];


    const D = 4;

    /** Doc */
    const E = 5;

    // comment
    const F = 6;

    #[Attr]
    const G = 7;
}
"#
    );
}

#[test]
fn property_spacing_multiline() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertySpacingSniff"#,
            r#"{"minLinesCountBeforeMultiline": 2, "maxLinesCountBeforeMultiline": 2}"#,
            r#"<?php
class A
{
    public $a;
    public $b;


    public $c = [
        1,
    ];
    public $d;
    /** Doc */
    public $e;

    // comment
    public $f;



    #[Attr]
    public $g;
}
"#,
        ),
        r#"<?php
class A
{
    public $a;
    public $b;

    public $c = [
        1,
    ];


    public $d;

    /** Doc */
    public $e;

    // comment
    public $f;

    #[Attr]
    public $g;
}
"#
    );
}

#[test]
fn enum_case_spacing_multiline() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EnumCaseSpacingSniff"#,
            r#"{"minLinesCountBeforeMultiline": 2, "maxLinesCountBeforeMultiline": 2}"#,
            r#"<?php
enum A
{
    case A;
    case B;


    case C;
    /** Doc */
    case D;

    // comment
    case E;



    #[Attr]
    case F;
}
"#,
        ),
        r#"<?php
enum A
{
    case A;
    case B;

    case C;

    /** Doc */
    case D;

    // comment
    case E;

    #[Attr]
    case F;
}
"#
    );
}

#[test]
fn constant_spacing_multiline_min() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff"#,
            r#"{"minLinesCountBeforeMultiline": 1}"#,
            r#"<?php
class A
{
    const A = 1;
    const B = 2;


    const C = [
        1,
    ];
    const D = 4;
    /** Doc */
    const E = 5;

    // comment
    const F = 6;



    #[Attr]
    const G = 7;
}
"#,
        ),
        r#"<?php
class A
{
    const A = 1;
    const B = 2;

    const C = [
        1,
    ];

    const D = 4;

    /** Doc */
    const E = 5;

    // comment
    const F = 6;

    #[Attr]
    const G = 7;
}
"#
    );
}

#[test]
fn property_spacing_multiline_min() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertySpacingSniff"#,
            r#"{"minLinesCountBeforeMultiline": 1}"#,
            r#"<?php
class A
{
    public $a;
    public $b;


    public $c = [
        1,
    ];
    public $d;
    /** Doc */
    public $e;

    // comment
    public $f;



    #[Attr]
    public $g;
}
"#,
        ),
        r#"<?php
class A
{
    public $a;
    public $b;

    public $c = [
        1,
    ];

    public $d;

    /** Doc */
    public $e;

    // comment
    public $f;

    #[Attr]
    public $g;
}
"#
    );
}

#[test]
fn enum_case_spacing_multiline_min() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EnumCaseSpacingSniff"#,
            r#"{"minLinesCountBeforeMultiline": 1}"#,
            r#"<?php
enum A
{
    case A;
    case B;


    case C;
    /** Doc */
    case D;

    // comment
    case E;



    #[Attr]
    case F;
}
"#,
        ),
        r#"<?php
enum A
{
    case A;
    case B;

    case C;

    /** Doc */
    case D;

    // comment
    case E;

    #[Attr]
    case F;
}
"#
    );
}

#[test]
fn constant_spacing_multiline_max() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ConstantSpacingSniff"#,
            r#"{"maxLinesCountBeforeMultiline": 0, "minLinesCountBeforeWithoutComment": 1}"#,
            r#"<?php
class A
{
    const A = 1;
    const B = 2;


    const C = [
        1,
    ];
    const D = 4;
    /** Doc */
    const E = 5;

    // comment
    const F = 6;



    #[Attr]
    const G = 7;
}
"#,
        ),
        r#"<?php
class A
{
    const A = 1;

    const B = 2;

    const C = [
        1,
    ];

    const D = 4;

    /** Doc */
    const E = 5;

    // comment
    const F = 6;

    #[Attr]
    const G = 7;
}
"#
    );
}

#[test]
fn property_spacing_multiline_max() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertySpacingSniff"#,
            r#"{"maxLinesCountBeforeMultiline": 0, "minLinesCountBeforeWithoutComment": 1}"#,
            r#"<?php
class A
{
    public $a;
    public $b;


    public $c = [
        1,
    ];
    public $d;
    /** Doc */
    public $e;

    // comment
    public $f;



    #[Attr]
    public $g;
}
"#,
        ),
        r#"<?php
class A
{
    public $a;

    public $b;

    public $c = [
        1,
    ];

    public $d;

    /** Doc */
    public $e;

    // comment
    public $f;

    #[Attr]
    public $g;
}
"#
    );
}

#[test]
fn enum_case_spacing_multiline_max() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EnumCaseSpacingSniff"#,
            r#"{"maxLinesCountBeforeMultiline": 0, "minLinesCountBeforeWithoutComment": 1}"#,
            r#"<?php
enum A
{
    case A;
    case B;


    case C;
    /** Doc */
    case D;

    // comment
    case E;



    #[Attr]
    case F;
}
"#,
        ),
        r#"<?php
enum A
{
    case A;

    case B;

    case C;

    /** Doc */
    case D;

    // comment
    case E;

    #[Attr]
    case F;
}
"#
    );
}

#[test]
fn parent_call_spacing_before() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ParentCallSpacingSniff"#,
            r#"{"linesCountBefore": 0}"#,
            r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();
        $a = 1;
        parent::b();
        $b = 2;


        parent::c();


    }

    public function b()
    {

        parent::b();

    }
}
"#,
        ),
        r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();

        $a = 1;
        parent::b();

        $b = 2;
        parent::c();
    }

    public function b()
    {
        parent::b();
    }
}
"#
    );
}

#[test]
fn parent_call_spacing_before_two() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ParentCallSpacingSniff"#,
            r#"{"linesCountBefore": 2}"#,
            r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();
        $a = 1;
        parent::b();
        $b = 2;


        parent::c();


    }

    public function b()
    {

        parent::b();

    }
}
"#,
        ),
        r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();

        $a = 1;


        parent::b();

        $b = 2;


        parent::c();
    }

    public function b()
    {
        parent::b();
    }
}
"#
    );
}

#[test]
fn parent_call_spacing_before_first() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ParentCallSpacingSniff"#,
            r#"{"linesCountBeforeFirst": 1}"#,
            r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();
        $a = 1;
        parent::b();
        $b = 2;


        parent::c();


    }

    public function b()
    {

        parent::b();

    }
}
"#,
        ),
        r#"<?php
class A extends B
{
    public function a()
    {

        parent::a();

        $a = 1;

        parent::b();

        $b = 2;

        parent::c();
    }

    public function b()
    {

        parent::b();
    }
}
"#
    );
}

#[test]
fn parent_call_spacing_after() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ParentCallSpacingSniff"#,
            r#"{"linesCountAfter": 0}"#,
            r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();
        $a = 1;
        parent::b();
        $b = 2;


        parent::c();


    }

    public function b()
    {

        parent::b();

    }
}
"#,
        ),
        r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();
        $a = 1;

        parent::b();
        $b = 2;

        parent::c();
    }

    public function b()
    {
        parent::b();
    }
}
"#
    );
}

#[test]
fn parent_call_spacing_after_two() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ParentCallSpacingSniff"#,
            r#"{"linesCountAfter": 2}"#,
            r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();
        $a = 1;
        parent::b();
        $b = 2;


        parent::c();


    }

    public function b()
    {

        parent::b();

    }
}
"#,
        ),
        r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();


        $a = 1;

        parent::b();


        $b = 2;

        parent::c();
    }

    public function b()
    {
        parent::b();
    }
}
"#
    );
}

#[test]
fn parent_call_spacing_after_last() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ParentCallSpacingSniff"#,
            r#"{"linesCountAfterLast": 1}"#,
            r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();
        $a = 1;
        parent::b();
        $b = 2;


        parent::c();


    }

    public function b()
    {

        parent::b();

    }
}
"#,
        ),
        r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();

        $a = 1;

        parent::b();

        $b = 2;

        parent::c();

    }

    public function b()
    {
        parent::b();

    }
}
"#
    );
}

#[test]
fn parent_call_spacing_all() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ParentCallSpacingSniff"#,
            r#"{"linesCountBefore": 0, "linesCountBeforeFirst": 2, "linesCountAfter": 0, "linesCountAfterLast": 2}"#,
            r#"<?php
class A extends B
{
    public function a()
    {
        parent::a();
        $a = 1;
        parent::b();
        $b = 2;


        parent::c();


    }

    public function b()
    {

        parent::b();

    }
}
"#,
        ),
        r#"<?php
class A extends B
{
    public function a()
    {


        parent::a();
        $a = 1;
        parent::b();
        $b = 2;
        parent::c();


    }

    public function b()
    {


        parent::b();


    }
}
"#
    );
}

#[test]
fn empty_lines_around_class_braces_none() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EmptyLinesAroundClassBracesSniff"#,
            r#"{"linesCountAfterOpeningBrace": 0, "linesCountBeforeClosingBrace": 0}"#,
            r#"<?php
class A
{
    public $a;
}
class B
{

    public $b;

}
interface C
{


    public function c();


}
trait D {}
enum E
{
}
$a = new class {
    public $f;
};
"#,
        ),
        r#"<?php
class A
{
    public $a;
}
class B
{
    public $b;
}
interface C
{
    public function c();
}
trait D {
}
enum E
{
}
$a = new class {
    public $f;
};
"#
    );
}

#[test]
fn empty_lines_around_class_braces_after_opening() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EmptyLinesAroundClassBracesSniff"#,
            r#"{"linesCountAfterOpeningBrace": 2}"#,
            r#"<?php
class A
{
    public $a;
}
class B
{

    public $b;

}
interface C
{


    public function c();


}
trait D {}
enum E
{
}
$a = new class {
    public $f;
};
"#,
        ),
        r#"<?php
class A
{
    public $a;
}
class B
{

    public $b;

}
interface C
{


    public function c();


}
trait D {}
enum E
{
}
$a = new class {
    public $f;
};
"#
    );
}

#[test]
fn empty_lines_around_class_braces_before_closing() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EmptyLinesAroundClassBracesSniff"#,
            r#"{"linesCountBeforeClosingBrace": 0}"#,
            r#"<?php
class A
{
    public $a;
}
class B
{

    public $b;

}
interface C
{


    public function c();


}
trait D {}
enum E
{
}
$a = new class {
    public $f;
};
"#,
        ),
        r#"<?php
class A
{
    public $a;
}
class B
{

    public $b;

}
interface C
{


    public function c();


}
trait D {}
enum E
{
}
$a = new class {
    public $f;
};
"#
    );
}

#[test]
fn empty_lines_around_class_braces_two_and_three() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EmptyLinesAroundClassBracesSniff"#,
            r#"{"linesCountAfterOpeningBrace": 2, "linesCountBeforeClosingBrace": 3}"#,
            r#"<?php
class A
{
    public $a;
}
class B
{

    public $b;

}
interface C
{


    public function c();


}
trait D {}
enum E
{
}
$a = new class {
    public $f;
};
"#,
        ),
        r#"<?php
class A
{


    public $a;



}
class B
{


    public $b;



}
interface C
{


    public function c();



}
trait D {



}
enum E
{



}
$a = new class {


    public $f;



};
"#
    );
}

#[test]
fn empty_lines_around_class_braces_defaults() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\EmptyLinesAroundClassBracesSniff"#,
            r#"{"linesCountAfterOpeningBrace": 1, "linesCountBeforeClosingBrace": 1}"#,
            r#"<?php
class A
{
    public $a;
}
class B
{

    public $b;

}
interface C
{


    public function c();


}
trait D {}
enum E
{
}
$a = new class {
    public $f;
};
"#,
        ),
        r#"<?php
class A
{

    public $a;

}
class B
{

    public $b;

}
interface C
{

    public function c();

}
trait D {

}
enum E
{

}
$a = new class {

    public $f;

};
"#
    );
}

#[test]
fn trait_use_order_case_sensitive() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseOrderSniff"#,
            r#"{"caseSensitive": true}"#,
            r#"<?php
class A
{
    use b, A, C;
    use Zed;
    // about abc
    use abc;
    use \X\b, \X\B, \X\a;
    use Abd {
        a as b;
    }
}
"#,
        ),
        r#"<?php
class A
{
    use A, C, b;
    use Abd {
		a as b;
	}
    use \X\B, \X\a, \X\b;
    use Zed;
    // about abc
	use abc;
}
"#
    );
}

#[test]
fn trait_use_order_case_insensitive() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseOrderSniff"#,
            r#"{"caseSensitive": false}"#,
            r#"<?php
class A
{
    use b, A, C;
    use Zed;
    // about abc
    use abc;
    use \X\b, \X\B, \X\a;
    use Abd {
        a as b;
    }
}
"#,
        ),
        r#"<?php
class A
{
    use A, b, C;
    // about abc
	use abc;
    use Abd {
		a as b;
	}
    use \X\a, \X\b, \X\B;
    use Zed;
}
"#
    );
}

#[test]
fn trait_use_order_other_value() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseOrderSniff"#,
            r#"{"caseSensitive": 1}"#,
            r#"<?php
class A
{
    use b, A, C;
    use Zed;
    // about abc
    use abc;
    use \X\b, \X\B, \X\a;
    use Abd {
        a as b;
    }
}
"#,
        ),
        r#"<?php
class A
{
    use A, b, C;
    // about abc
	use abc;
    use Abd {
		a as b;
	}
    use \X\a, \X\b, \X\B;
    use Zed;
}
"#
    );
}

#[test]
fn trait_use_spacing_before_first() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 0}"#,
            r#"<?php
class A
{
    use A;

    use B;
    use C;
    public $a;
}
class B
{

    // comment
    use A;


    use B;

}
class C
{
    const A = 1;
    use A;
    use B {
        a as b;
    }


    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{
    use A;
    use B;
    use C;

    public $a;
}
class B
{
    // comment
    use A;
    use B;

}
class C
{
    const A = 1;
    use A;
    use B {
        a as b;
    }

    const B = 2;
}
"#
    );
}

#[test]
fn trait_use_spacing_before_first_two() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 2}"#,
            r#"<?php
class A
{
    use A;

    use B;
    use C;
    public $a;
}
class B
{

    // comment
    use A;


    use B;

}
class C
{
    const A = 1;
    use A;
    use B {
        a as b;
    }


    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{


    use A;
    use B;
    use C;

    public $a;
}
class B
{


    // comment
    use A;
    use B;

}
class C
{
    const A = 1;


    use A;
    use B {
        a as b;
    }

    const B = 2;
}
"#
    );
}

#[test]
fn trait_use_spacing_before_first_in_class() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUseWhenFirstInClass": 0}"#,
            r#"<?php
class A
{
    use A;

    use B;
    use C;
    public $a;
}
class B
{

    // comment
    use A;


    use B;

}
class C
{
    const A = 1;
    use A;
    use B {
        a as b;
    }


    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{
    use A;
    use B;
    use C;

    public $a;
}
class B
{
    // comment
    use A;
    use B;

}
class C
{
    const A = 1;

    use A;
    use B {
        a as b;
    }

    const B = 2;
}
"#
    );
}

#[test]
fn trait_use_spacing_before_first_in_class_null() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 2, "linesCountBeforeFirstUseWhenFirstInClass": null}"#,
            r#"<?php
class A
{
    use A;

    use B;
    use C;
    public $a;
}
class B
{

    // comment
    use A;


    use B;

}
class C
{
    const A = 1;
    use A;
    use B {
        a as b;
    }


    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{


    use A;
    use B;
    use C;

    public $a;
}
class B
{


    // comment
    use A;
    use B;

}
class C
{
    const A = 1;


    use A;
    use B {
        a as b;
    }

    const B = 2;
}
"#
    );
}

#[test]
fn trait_use_spacing_between() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseSpacingSniff"#,
            r#"{"linesCountBetweenUses": 1}"#,
            r#"<?php
class A
{
    use A;

    use B;
    use C;
    public $a;
}
class B
{

    // comment
    use A;


    use B;

}
class C
{
    const A = 1;
    use A;
    use B {
        a as b;
    }


    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{

    use A;

    use B;

    use C;

    public $a;
}
class B
{

    // comment
    use A;

    use B;

}
class C
{
    const A = 1;

    use A;

    use B {
        a as b;
    }

    const B = 2;
}
"#
    );
}

#[test]
fn trait_use_spacing_after_last() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseSpacingSniff"#,
            r#"{"linesCountAfterLastUse": 0}"#,
            r#"<?php
class A
{
    use A;

    use B;
    use C;
    public $a;
}
class B
{

    // comment
    use A;


    use B;

}
class C
{
    const A = 1;
    use A;
    use B {
        a as b;
    }


    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{

    use A;
    use B;
    use C;
    public $a;
}
class B
{

    // comment
    use A;
    use B;

}
class C
{
    const A = 1;

    use A;
    use B {
        a as b;
    }
    const B = 2;
}
"#
    );
}

#[test]
fn trait_use_spacing_after_last_null() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseSpacingSniff"#,
            r#"{"linesCountAfterLastUse": null}"#,
            r#"<?php
class A
{
    use A;

    use B;
    use C;
    public $a;
}
class B
{

    // comment
    use A;


    use B;

}
class C
{
    const A = 1;
    use A;
    use B {
        a as b;
    }


    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{

    use A;
    use B;
    use C;
    public $a;
}
class B
{

    // comment
    use A;
    use B;

}
class C
{
    const A = 1;

    use A;
    use B {
        a as b;
    }


    const B = 2;
}
"#
    );
}

#[test]
fn trait_use_spacing_after_last_in_class() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseSpacingSniff"#,
            r#"{"linesCountAfterLastUseWhenLastInClass": 0}"#,
            r#"<?php
class A
{
    use A;

    use B;
    use C;
    public $a;
}
class B
{

    // comment
    use A;


    use B;

}
class C
{
    const A = 1;
    use A;
    use B {
        a as b;
    }


    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{

    use A;
    use B;
    use C;

    public $a;
}
class B
{

    // comment
    use A;
    use B;
}
class C
{
    const A = 1;

    use A;
    use B {
        a as b;
    }

    const B = 2;
}
"#
    );
}

#[test]
fn trait_use_spacing_all() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\TraitUseSpacingSniff"#,
            r#"{"linesCountBeforeFirstUse": 2, "linesCountBeforeFirstUseWhenFirstInClass": 1, "linesCountBetweenUses": 2, "linesCountAfterLastUse": 2, "linesCountAfterLastUseWhenLastInClass": 2}"#,
            r#"<?php
class A
{
    use A;

    use B;
    use C;
    public $a;
}
class B
{

    // comment
    use A;


    use B;

}
class C
{
    const A = 1;
    use A;
    use B {
        a as b;
    }


    const B = 2;
}
"#,
        ),
        r#"<?php
class A
{

    use A;


    use B;


    use C;


    public $a;
}
class B
{

    // comment
    use A;


    use B;


}
class C
{
    const A = 1;


    use A;


    use B {
        a as b;
    }


    const B = 2;
}
"#
    );
}

#[test]
fn property_declaration_modifiers_order() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertyDeclarationSniff"#,
            r#"{"modifiersOrder": ["static, readonly", "var, public, protected, private", "final, abstract"]}"#,
            r#"<?php
class A
{
    static public $a;
    readonly  private   int $b;
    public   static ? int $c;
    final protected static  string  $d;
    var $e;
    private(set) public int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#,
        ),
        r#"<?php
class A
{
    static public $a;
    readonly  private int $b;
    static public ?int $c;
    static protected final string $d;
    var $e;
    public private(set) int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#
    );
}

#[test]
fn property_declaration_modifiers_order_one_per_group() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertyDeclarationSniff"#,
            r#"{"modifiersOrder": ["readonly", "static", "private", "public"]}"#,
            r#"<?php
class A
{
    static public $a;
    readonly  private   int $b;
    public   static ? int $c;
    final protected static  string  $d;
    var $e;
    private(set) public int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#,
        ),
        r#"<?php
class A
{
    static public $a;
    readonly  private int $b;
    static public ?int $c;
    static final protected string $d;
    var $e;
    public private(set) int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#
    );
}

#[test]
fn property_declaration_empty_modifiers_order() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertyDeclarationSniff"#,
            r#"{"modifiersOrder": []}"#,
            r#"<?php
class A
{
    static public $a;
    readonly  private   int $b;
    public   static ? int $c;
    final protected static  string  $d;
    var $e;
    private(set) public int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#,
        ),
        r#"<?php
class A
{
    public static $a;
    private readonly int $b;
    public   static ?int $c;
    final protected static string $d;
    var $e;
    public private(set) int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#
    );
}

#[test]
fn property_declaration_unknown_modifier() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertyDeclarationSniff"#,
            r#"{"modifiersOrder": ["public, foo"]}"#,
            r#"<?php
class A
{
    static public $a;
    readonly  private   int $b;
    public   static ? int $c;
    final protected static  string  $d;
    var $e;
    private(set) public int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#,
        ),
        r#"<?php
class A
{
    static public $a;
    readonly  private   int $b;
    public   static ? int $c;
    final protected static  string  $d;
    var $e;
    private(set) public int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#
    );
}

#[test]
fn property_declaration_check_promoted() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertyDeclarationSniff"#,
            r#"{"checkPromoted": true}"#,
            r#"<?php
class A
{
    static public $a;
    readonly  private   int $b;
    public   static ? int $c;
    final protected static  string  $d;
    var $e;
    private(set) public int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#,
        ),
        r#"<?php
class A
{
    public static $a;
    private readonly int $b;
    public   static ?int $c;
    final protected static string $d;
    var $e;
    public private(set) int $f;

    public function __construct(private readonly int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#
    );
}

#[test]
fn property_declaration_multiple_spaces() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertyDeclarationSniff"#,
            r#"{"enableMultipleSpacesBetweenModifiersCheck": true}"#,
            r#"<?php
class A
{
    static public $a;
    readonly  private   int $b;
    public   static ? int $c;
    final protected static  string  $d;
    var $e;
    private(set) public int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#,
        ),
        r#"<?php
class A
{
    public static $a;
    private readonly int $b;
    public static ?int $c;
    final protected static string $d;
    var $e;
    public private(set) int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#
    );
}

#[test]
fn property_declaration_promoted_with_spaces() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\PropertyDeclarationSniff"#,
            r#"{"checkPromoted": true, "enableMultipleSpacesBetweenModifiersCheck": true}"#,
            r#"<?php
class A
{
    static public $a;
    readonly  private   int $b;
    public   static ? int $c;
    final protected static  string  $d;
    var $e;
    private(set) public int $f;

    public function __construct(readonly  private int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#,
        ),
        r#"<?php
class A
{
    public static $a;
    private readonly int $b;
    public static ?int $c;
    final protected static string $d;
    var $e;
    public private(set) int $f;

    public function __construct(private readonly int $g, static $h = 1)
    {
    }

    public static function a() {}
}
"#
    );
}

#[test]
fn require_constructor_property_promotion_disabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireConstructorPropertyPromotionSniff"#,
            r#"{"enable": false}"#,
            r#"<?php
class A
{
    private int $a;

    public function __construct(int $a)
    {
        $this->a = $a;
    }
}
"#,
        ),
        r#"<?php
class A
{
    private int $a;

    public function __construct(int $a)
    {
        $this->a = $a;
    }
}
"#
    );
}

#[test]
fn require_constructor_property_promotion_enabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireConstructorPropertyPromotionSniff"#,
            r#"{"enable": true}"#,
            r#"<?php
class A
{
    private int $a;

    public function __construct(int $a)
    {
        $this->a = $a;
    }
}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(private int $a)
    {
    }
}
"#
    );
}

#[test]
fn class_structure_shortcuts() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r#"{"groups": ["uses", "enum cases", "constants", "properties", "methods"]}"#,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
	use T;

	const E = 1;

	private $c;

	public $d;

    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}
}
"#
    );
}

#[test]
fn class_structure_methods_first() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r#"{"groups": ["uses", "methods", "properties", "constants, enum cases"]}"#,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
	use T;

    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;
}
"#
    );
}

#[test]
fn class_structure_invoke_method() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r#"{"groups": ["uses", "enum cases", "constants", "properties", "invoke method", "methods"]}"#,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
	use T;

	const E = 1;

	private $c;

	public $d;

	public function __invoke() {}

    private function z() {}

    public function b() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}
}
"#
    );
}

#[test]
fn class_structure_spaces_and_case() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r#"{"groups": [" Uses ", "ENUM   cases", "", "constants", "properties", "private  methods", "methods"]}"#,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
	use T;

	const E = 1;

	private $c;

	public $d;

    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}
}
"#
    );
}

#[test]
fn class_structure_unknown_group() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r#"{"groups": ["uses", "things"]}"#,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#
    );
}

#[test]
fn class_structure_missing_group() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r#"{"groups": ["uses", "constants", "properties", "methods"]}"#,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#
    );
}

#[test]
fn class_structure_method_groups() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r##"{"groups": ["uses", "enum cases", "constants", "properties", "hooks", "inject method", "inject methods", "methods", "last"], "methodGroups": {"inject method": "inject", "inject methods": "inject*", "hooks": "#Hook, @before", "last": "*z"}}"##,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
	use T;

	const E = 1;

	private $c;

	public $d;

	/** @before */
	public function prepare() {}

	#[Hook]
	public function hooked() {}

	public function inject() {}

	public function injectFoo() {}

    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    public static function create(): self {}

    public function __construct() {}
}
"#
    );
}

#[test]
fn class_structure_method_groups_out_of_order() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r#"{"groups": ["uses", "enum cases", "constants", "properties", "methods", "b", "a"], "methodGroups": {"b": "inject*", "a": "inject*, hooked"}}"#,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
	use T;

	const E = 1;

	private $c;

	public $d;

    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

	public function inject() {}

	public static function create(): self {}

	public function __construct() {}

	public function injectFoo() {}

    #[Hook]
    public function hooked() {}
}
"#
    );
}

#[test]
fn class_structure_method_group_not_in_groups() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r##"{"groups": ["uses", "enum cases", "constants", "properties", "methods"], "methodGroups": {"hooks": "#Hook"}}"##,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#
    );
}

#[test]
fn class_structure_method_groups_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r##"{"methodGroups": {"hooks": "#Hook"}}"##,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#
    );
}

#[test]
fn class_structure_method_group_list() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r#"{"groups": ["uses", "enum cases", "constants", "properties", "methods", "0"], "methodGroups": ["inject*"]}"#,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
	use T;

	const E = 1;

	private $c;

	public $d;

    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

	public function inject() {}

	public static function create(): self {}

	public function __construct() {}

    public function injectFoo() {}
}
"#
    );
}

#[test]
fn class_structure_same_rank() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ClassStructureSniff"#,
            r#"{"groups": ["uses", "enum cases", "constants", "properties", "constructor", "public methods, magic methods", "methods"]}"#,
            r#"<?php
class A
{
    private function z() {}

    public function b() {}

    public function __invoke() {}

    public function __toString() {}

    /** @before */
    public function prepare() {}

    #[Hook]
    public function hooked() {}

    public function injectFoo() {}

    public function inject() {}

    public static function create(): self {}

    public function __construct() {}

    private $c;

    public $d;

    const E = 1;

    use T;
}
"#,
        ),
        r#"<?php
class A
{
	use T;

	const E = 1;

	private $c;

	public $d;

	public function __construct() {}

	public function b() {}

	public function __invoke() {}

	public function __toString() {}

	/** @before */
	public function prepare() {}

	#[Hook]
	public function hooked() {}

	public function injectFoo() {}

	public function inject() {}

    private function z() {}

    public static function create(): self {}
}
"#
    );
}
