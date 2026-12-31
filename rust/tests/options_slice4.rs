//! Options of the Slevomat class, commenting and control structure sniffs; the
//! expected code and errors come from blink.

use std::path::Path;

use ecs_rust::ecs_config::read;
use ecs_rust::fixer::Fixer;
use ecs_rust::runner::find_errors;
use ecs_rust::stream::Stream;

fn configured(class: &str, config: &str) -> Vec<Box<dyn Fixer>> {
    let json = format!(
        r#"{{"rules": [{{"class": {}, "config": {config}}}]}}"#,
        json_string(class)
    );
    let config = read(&json).unwrap();
    assert!(config.ignored_options.is_empty());
    config.fixers
}

fn fix(class: &str, config: &str, code: &str) -> String {
    let mut s = Stream::from_source(code.as_bytes());
    for fixer in &configured(class, config) {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    String::from_utf8(s.render()).unwrap()
}

/// The lines of the errors of the sniff.
fn error_lines(class: &str, config: &str, code: &str) -> Vec<usize> {
    let errors = find_errors(
        &configured(class, config),
        code.as_bytes(),
        Path::new("a.php"),
    );
    errors.iter().map(|e| e.line).collect()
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

#[test]
fn modern_class_name_reference_not_on_objects() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ModernClassNameReferenceSniff"#,
            r#"{"enableOnObjects": false}"#,
            r#"<?php
final class A extends B
{
    public function x($o)
    {
        echo get_class($o);
        echo get_class($this);
        echo get_class();
        echo __CLASS__;
    }
}
"#,
        ),
        r#"<?php
final class A extends B
{
    public function x($o)
    {
        echo get_class($o);
        echo static::class;
        echo self::class;
        echo self::class;
    }
}
"#
    );
}

#[test]
fn modern_class_name_reference_on_objects() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\ModernClassNameReferenceSniff"#,
            r#"{"enableOnObjects": true}"#,
            r#"<?php
final class A extends B
{
    public function x($o)
    {
        echo get_class($o);
        echo get_class($this);
        echo get_class();
        echo __CLASS__;
    }
}
"#,
        ),
        r#"<?php
final class A extends B
{
    public function x($o)
    {
        echo $o::class;
        echo static::class;
        echo self::class;
        echo self::class;
    }
}
"#
    );
}

#[test]
fn multi_line_signature_min_line_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 40}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(
		private int $a,
		string $b
	)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_always() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 0}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(
		private int $a,
		string $b
	)
    {
    }

    public function testShort(
		$a,
		$b
	)
    {
    }

    public function attr(
		#[Foo] $a
	);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_min_parameters_count() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minParametersCount": 2}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(
		private int $a,
		string $b
	)
    {
    }

    public function testShort(
		$a,
		$b
	)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_both_limits_fix_nothing() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 0, "minParametersCount": 1}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_with_promoted_properties() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"withPromotedProperties": true}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(
		private int $a,
		string $b
	)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_with_parameters_with_attributes() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"withParametersWithAttributes": true}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(
		#[Foo] $a
	);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_included_patterns() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 0, "includedMethodPatterns": ["/^test/"]}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort(
		$a,
		$b
	)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_excluded_patterns() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 0, "excludedMethodPatterns": ["/^TEST/i", "/^__/"]}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(
		#[Foo] $a
	);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn multi_line_signature_invalid_pattern_fixes_nothing() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireMultiLineMethodSignatureSniff"#,
            r#"{"minLineLength": 0, "excludedMethodPatterns": ["bad"]}"#,
            r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#,
        ),
        r#"<?php
class A
{
    public function __construct(private int $a, string $b)
    {
    }

    public function testShort($a, $b)
    {
    }

    public function attr(#[Foo] $a);

    public function none()
    {
    }
}

function free($a, $b, $c) {}
"#
    );
}

#[test]
fn single_line_signature_max_line_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"#,
            r#"{"maxLineLength": 40}"#,
            r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#,
        ),
        r#"<?php
class A
{
	public function a($a, $b) {
    }

	public function testB(int $a): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#
    );
}

#[test]
fn single_line_signature_any_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"#,
            r#"{"maxLineLength": 0}"#,
            r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#,
        ),
        r#"<?php
class A
{
	public function a($a, $b) {
    }

	public function testB(int $a): void;

	public function longOne(string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, string $cccccccccccccccccccccccccccccccccccccccc): void {
    }
}
"#
    );
}

#[test]
fn single_line_signature_included_patterns() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"#,
            r#"{"includedMethodPatterns": ["/^test/"]}"#,
            r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#,
        ),
        r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

	public function testB(int $a): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#
    );
}

#[test]
fn single_line_signature_excluded_patterns() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"#,
            r#"{"excludedMethodPatterns": ["/^test/", "/One$/"]}"#,
            r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#,
        ),
        r#"<?php
class A
{
	public function a($a, $b) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#
    );
}

#[test]
fn single_line_signature_invalid_pattern_fixes_nothing() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Classes\RequireSingleLineMethodSignatureSniff"#,
            r#"{"includedMethodPatterns": ["/(?<=a)b/"]}"#,
            r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#,
        ),
        r#"<?php
class A
{
    public function a(
        $a,
        $b
    ) {
    }

    public function testB(
        int $a
    ): void;

    public function longOne(
        string $aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa,
        string $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb,
        string $cccccccccccccccccccccccccccccccccccccccc
    ): void {
    }
}
"#
    );
}

#[test]
fn annotation_name_configured() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\AnnotationNameSniff"#,
            r#"{"annotations": ["@Foo", "orm\\Column", "inheritDoc", "foo"]}"#,
            r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@Foo} text
 */
function a($a) {}

/** @foo {@FOO} */
class X {}

/**
 * Text {@Foo} and {@INHERITDOC}.
 */
class Y {}
"#,
        ),
        r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@foo} text
 */
function a($a) {}

/** @foo {@foo} */
class X {}

/**
 * Text {@foo} and {@inheritDoc}.
 */
class Y {}
"#
    );
}

#[test]
fn annotation_name_other_names() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\AnnotationNameSniff"#,
            r#"{"annotations": ["return", "Orm\\Column", " "]}"#,
            r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@Foo} text
 */
function a($a) {}

/** @foo {@FOO} */
class X {}

/**
 * Text {@Foo} and {@INHERITDOC}.
 */
class Y {}
"#,
        ),
        r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@Foo} text
 */
function a($a) {}

/** @foo {@FOO} */
class X {}

/**
 * Text {@Foo} and {@INHERITDOC}.
 */
class Y {}
"#
    );
}

#[test]
fn annotation_name_no_names() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\AnnotationNameSniff"#,
            r#"{"annotations": []}"#,
            r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@Foo} text
 */
function a($a) {}

/** @foo {@FOO} */
class X {}

/**
 * Text {@Foo} and {@INHERITDOC}.
 */
class Y {}
"#,
        ),
        r#"<?php
namespace App;

use Lib\Orm;

/**
 * @FOO bar
 * @orm\column
 * @Return int
 * {@Foo} text
 */
function a($a) {}

/** @foo {@FOO} */
class X {}

/**
 * Text {@Foo} and {@INHERITDOC}.
 */
class Y {}
"#
    );
}

#[test]
fn doc_comment_spacing_before_first_content() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"linesCountBeforeFirstContent": 1}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
	 *
	 * Description.
	 *
	 * @param int $a
     * @param int $b
	 * @return int
     * @throws \Exception
	 * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
	 */
    public function b($a) {}
}
"#
    );
}

#[test]
fn doc_comment_spacing_between_description_and_annotations() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"linesCountBetweenDescriptionAndAnnotations": 2}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * Description.
	 *
	 *
	 * @param int $a
     * @param int $b
	 * @return int
     * @throws \Exception
	 * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
	 * @return int
     * @param int $a
	 */
    public function b($a) {}
}
"#
    );
}

#[test]
fn doc_comment_spacing_between_different_annotations_types() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"linesCountBetweenDifferentAnnotationsTypes": 1}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * Description.
	 *
	 * @param int $a
     * @param int $b
     *
     * @return int
	 *
	 * @throws \Exception
	 *
	 * @see foo
	 *
	 * @phpstan-param int $a
	 *
	 * @ORM\Column
     */
    public function a($a, $b) {}

    /**
	 * @return int
	 *
	 * @param int $a
	 */
    public function b($a) {}
}
"#
    );
}

#[test]
fn doc_comment_spacing_after_last_content() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"linesCountAfterLastContent": 1}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * Description.
	 *
	 * @param int $a
     * @param int $b
	 * @return int
     * @throws \Exception
	 * @see foo
     * @phpstan-param int $a
     * @ORM\Column
	 *
	 */
    public function a($a, $b) {}

    /**
	 * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#
    );
}

#[test]
fn doc_comment_spacing_annotations_groups() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"annotationsGroups": ["@param,@return", "@throws, @see ,", "@phpstan-,@ORM\\"]}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * Description.
	 *
	 * @param int $a
	 * @param int $b
	 * @return int
	 *
	 * @throws \Exception
	 * @see foo
	 *
	 * @phpstan-param int $a
	 * @ORM\Column
     */
    public function a($a, $b) {}

    /**
	 * @param int $a
	 * @return int
	 */
    public function b($a) {}
}
"#
    );
}

#[test]
fn doc_comment_spacing_between_annotations_groups() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\DocCommentSpacingSniff"#,
            r#"{"annotationsGroups": ["@return", "@param"], "linesCountBetweenAnnotationsGroups": 2}"#,
            r#"<?php
class A
{
    /**
     * Description.
     * @param int $a
     * @param int $b
     *
     * @return int
     * @throws \Exception
     *
     *
     * @see foo
     * @phpstan-param int $a
     * @ORM\Column
     */
    public function a($a, $b) {}

    /**
     *
     * @return int
     * @param int $a
     *
     */
    public function b($a) {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * Description.
	 *
	 * @return int
	 *
	 *
	 * @param int $a
	 * @param int $b
	 *
	 *
	 * @throws \Exception
	 * @see foo
	 * @phpstan-param int $a
	 * @ORM\Column
     */
    public function a($a, $b) {}

    /**
	 * @return int
	 *
	 *
	 * @param int $a
	 */
    public function b($a) {}
}
"#
    );
}

#[test]
fn inline_doc_comment_declaration_above_return() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\InlineDocCommentDeclarationSniff"#,
            r#"{"allowDocCommentAboveReturn": true}"#,
            r#"<?php
function a() {
    /* @var $a int */
    $a = 1;
    /** @var $b string */
    $b = '';
    /** @var $c string */
    return $c;
    /* @var $d string */
    return $d;
}
"#,
        ),
        r#"<?php
function a() {
    /** @var int $a */
    $a = 1;
    /** @var string $b */
    $b = '';
    /** @var $c string */
    return $c;
    /** @var $d string */
    return $d;
}
"#
    );
}

#[test]
fn inline_doc_comment_declaration_not_above_return() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\InlineDocCommentDeclarationSniff"#,
            r#"{"allowDocCommentAboveReturn": false}"#,
            r#"<?php
function a() {
    /* @var $a int */
    $a = 1;
    /** @var $b string */
    $b = '';
    /** @var $c string */
    return $c;
    /* @var $d string */
    return $d;
}
"#,
        ),
        r#"<?php
function a() {
    /** @var int $a */
    $a = 1;
    /** @var string $b */
    $b = '';
    /** @var string $c */
    return $c;
    /** @var string $d */
    return $d;
}
"#
    );
}

#[test]
fn throws_annotations_order_case_sensitive() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\ThrowsAnnotationsOrderSniff"#,
            r#"{"caseSensitive": true}"#,
            r#"<?php
class A
{
    /**
     * @throws b
     * @throws A
     * @throws \Foo\Zed
     * @throws \Foo\abc
     * @throws C
     */
    public function a() {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * @throws A
	 * @throws C
	 * @throws \Foo\Zed
	 * @throws \Foo\abc
	 * @throws b
     */
    public function a() {}
}
"#
    );
}

#[test]
fn throws_annotations_order_case_insensitive() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\ThrowsAnnotationsOrderSniff"#,
            r#"{"caseSensitive": false}"#,
            r#"<?php
class A
{
    /**
     * @throws b
     * @throws A
     * @throws \Foo\Zed
     * @throws \Foo\abc
     * @throws C
     */
    public function a() {}
}
"#,
        ),
        r#"<?php
class A
{
    /**
     * @throws A
	 * @throws b
	 * @throws C
	 * @throws \Foo\abc
	 * @throws \Foo\Zed
     */
    public function a() {}
}
"#
    );
}

#[test]
fn useless_function_doc_comment_traversable_type_hints() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\UselessFunctionDocCommentSniff"#,
            r#"{"traversableTypeHints": ["Doctrine\\Collection", "\\Traversable"]}"#,
            r#"<?php
namespace App;

use Doctrine\Collection;

class A
{
    /**
     * @param Collection $a
     * @return \Traversable
     */
    public function a(Collection $a): \Traversable {}

    /**
     * @param \Doctrine\Collection $a
     * @param Other $b
     */
    public function b(Collection $a, Other $b) {}

    /**
     * @return Other
     */
    public function c(): Other {}
}
"#,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

class A
{
    /**
     * @param Collection $a
     * @return \Traversable
     */
    public function a(Collection $a): \Traversable {}

    /**
     * @param \Doctrine\Collection $a
     * @param Other $b
     */
    public function b(Collection $a, Other $b) {}

    public function c(): Other {}
}
"#
    );
}

#[test]
fn useless_function_doc_comment_traversable_in_namespace() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Commenting\UselessFunctionDocCommentSniff"#,
            r#"{"traversableTypeHints": ["\\App\\Other", " "]}"#,
            r#"<?php
namespace App;

use Doctrine\Collection;

class A
{
    /**
     * @param Collection $a
     * @return \Traversable
     */
    public function a(Collection $a): \Traversable {}

    /**
     * @param \Doctrine\Collection $a
     * @param Other $b
     */
    public function b(Collection $a, Other $b) {}

    /**
     * @return Other
     */
    public function c(): Other {}
}
"#,
        ),
        r#"<?php
namespace App;

use Doctrine\Collection;

class A
{
    public function a(Collection $a): \Traversable {}

    /**
     * @param \Doctrine\Collection $a
     * @param Other $b
     */
    public function b(Collection $a, Other $b) {}

    /**
     * @return Other
     */
    public function c(): Other {}
}
"#
    );
}

#[test]
fn assignment_in_condition_ignores_function_calls() {
    assert_eq!(
        error_lines(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\AssignmentInConditionSniff"#,
            r#"{"ignoreAssignmentsInsideFunctionCalls": true}"#,
            r#"<?php
if ($a = 1) {}
if (foo($a = 1)) {}
if ($b && ($a = 1)) {}
if ($b && ($a = 1) && bar($c = 2) && $o->m($d = 3)) {}
if (($x = foo()) === null) {} elseif (($y = 1) && baz($z = [1, ($q = 2)])) {}
do { $a = 1; } while (foo($b = 1));
do { $a = 1; } while ($b = 1);
if (isset($a) && empty($b = 1) && $f($g = 1)) {}
"#,
        ),
        [2, 4, 5, 6, 6, 8, 9, 9]
    );
}

#[test]
fn assignment_in_condition_inside_function_calls() {
    assert_eq!(
        error_lines(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\AssignmentInConditionSniff"#,
            r#"{"ignoreAssignmentsInsideFunctionCalls": false}"#,
            r#"<?php
if ($a = 1) {}
if (foo($a = 1)) {}
if ($b && ($a = 1)) {}
if ($b && ($a = 1) && bar($c = 2) && $o->m($d = 3)) {}
if (($x = foo()) === null) {} elseif (($y = 1) && baz($z = [1, ($q = 2)])) {}
do { $a = 1; } while (foo($b = 1));
do { $a = 1; } while ($b = 1);
if (isset($a) && empty($b = 1) && $f($g = 1)) {}
"#,
        ),
        [2, 3, 4, 5, 6, 6, 7, 8, 9]
    );
}

#[test]
fn disallow_short_ternary_operator_not_fixable() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\DisallowShortTernaryOperatorSniff"#,
            r#"{"fixable": false}"#,
            r#"<?php
$a = $b ?: $c;
"#,
        ),
        r#"<?php
$a = $b ?: $c;
"#
    );
}

#[test]
fn disallow_short_ternary_operator_fixable() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\DisallowShortTernaryOperatorSniff"#,
            r#"{"fixable": true}"#,
            r#"<?php
$a = $b ?: $c;
"#,
        ),
        r#"<?php
$a = $b ? $b : $c;
"#
    );
}

#[test]
fn require_ternary_operator_ignores_multi_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireTernaryOperatorSniff"#,
            r#"{"ignoreMultiLine": true}"#,
            r#"<?php
function a($a) {
    if ($a) {
        return 1;
    } else {
        return 2;
    }
    if ($a) {
        return foo(
            1
        );
    } else {
        return 2;
    }
    if ($a) {
        $b = 1;
    } else {
        $b = [
            2,
        ];
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    return $a ? 1 : 2;
    if ($a) {
        return foo(
            1
        );
    } else {
        return 2;
    }
    if ($a) {
        $b = 1;
    } else {
        $b = [
            2,
        ];
    }
}
"#
    );
}

#[test]
fn require_ternary_operator_multi_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireTernaryOperatorSniff"#,
            r#"{"ignoreMultiLine": false}"#,
            r#"<?php
function a($a) {
    if ($a) {
        return 1;
    } else {
        return 2;
    }
    if ($a) {
        return foo(
            1
        );
    } else {
        return 2;
    }
    if ($a) {
        $b = 1;
    } else {
        $b = [
            2,
        ];
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    return $a ? 1 : 2;
    return $a ? foo(
            1
        ) : 2;
    $b = $a ? 1 : [
            2,
        ];
}
"#
    );
}

#[test]
fn useless_ternary_operator_assumes_boolean() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\UselessTernaryOperatorSniff"#,
            r#"{"assumeAllConditionExpressionsAreAlreadyBoolean": true}"#,
            r#"<?php
$d = $e ? true : false;
$d = $e->f() ? false : true;
$d = $e === 1 ? false : true;
$d = $e ?: true;
return $a && $b ? false : true;
"#,
        ),
        r#"<?php
$d = $e;
$d = !$e->f();
$d = $e !== 1;
$d = $e;
return !$a || !$b;
"#
    );
}

#[test]
fn useless_ternary_operator_checks_boolean() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\UselessTernaryOperatorSniff"#,
            r#"{"assumeAllConditionExpressionsAreAlreadyBoolean": false}"#,
            r#"<?php
$d = $e ? true : false;
$d = $e->f() ? false : true;
$d = $e === 1 ? false : true;
$d = $e ?: true;
return $a && $b ? false : true;
"#,
        ),
        r#"<?php
$d = $e ? true : false;
$d = $e->f() ? false : true;
$d = $e !== 1;
$d = $e ?: true;
return !$a || !$b;
"#
    );
}

#[test]
fn catch_exceptions_order_case_sensitive() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Exceptions\CatchExceptionsOrderSniff"#,
            r#"{"caseSensitive": true}"#,
            r#"<?php
try {
} catch (b | A | \a\B | C | \a\A $e) {
} catch (Zed | abc | Abd $e) {
}
"#,
        ),
        r#"<?php
try {
} catch (A | C | \a\A | \a\B | b $e) {
} catch (Abd | Zed | abc $e) {
}
"#
    );
}

#[test]
fn catch_exceptions_order_case_insensitive() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Exceptions\CatchExceptionsOrderSniff"#,
            r#"{"caseSensitive": false}"#,
            r#"<?php
try {
} catch (b | A | \a\B | C | \a\A $e) {
} catch (Zed | abc | Abd $e) {
}
"#,
        ),
        r#"<?php
try {
} catch (A | \a\A | \a\B | b | C $e) {
} catch (abc | Abd | Zed $e) {
}
"#
    );
}

#[test]
fn catch_exceptions_order_other_value() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\Exceptions\CatchExceptionsOrderSniff"#,
            r#"{"caseSensitive": "yes"}"#,
            r#"<?php
try {
} catch (b | A | \a\B | C | \a\A $e) {
} catch (Zed | abc | Abd $e) {
}
"#,
        ),
        r#"<?php
try {
} catch (A | \a\A | \a\B | b | C $e) {
} catch (abc | Abd | Zed $e) {
}
"#
    );
}

#[test]
fn useless_if_condition_assumes_boolean() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\UselessIfConditionWithReturnSniff"#,
            r#"{"assumeAllConditionExpressionsAreAlreadyBoolean": true}"#,
            r#"<?php
function a($a, $b) {
    if ($a) {
        return true;
    }
    return false;
}
function b($a, $b) {
    if ($a->isIt() && $b) {
        return false;
    } else {
        return true;
    }
}
function c($a) {
    if ($a === 1) {
        return true;
    }
    return false;
}
function d($a) {
    if ($a) { // why
        return true;
    }
    return false;
}
"#,
        ),
        r#"<?php
function a($a, $b) {
    return $a;
}
function b($a, $b) {
    return !$a->isIt() || !$b;
}
function c($a) {
    return $a === 1;
}
function d($a) {
    if ($a) { // why
        return true;
    }
    return false;
}
"#
    );
}

#[test]
fn useless_if_condition_does_not_assume_boolean() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\UselessIfConditionWithReturnSniff"#,
            r#"{"assumeAllConditionExpressionsAreAlreadyBoolean": false}"#,
            r#"<?php
function a($a, $b) {
    if ($a) {
        return true;
    }
    return false;
}
function b($a, $b) {
    if ($a->isIt() && $b) {
        return false;
    } else {
        return true;
    }
}
function c($a) {
    if ($a === 1) {
        return true;
    }
    return false;
}
function d($a) {
    if ($a) { // why
        return true;
    }
    return false;
}
"#,
        ),
        r#"<?php
function a($a, $b) {
    if ($a) {
        return true;
    }
    return false;
}
function b($a, $b) {
    return !$a->isIt() || !$b;
}
function c($a) {
    return $a === 1;
}
function d($a) {
    if ($a) { // why
        return true;
    }
    return false;
}
"#
    );
}

#[test]
fn require_yoda_always_variable_on_right() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireYodaComparisonSniff"#,
            r#"{"alwaysVariableOnRight": true}"#,
            r#"<?php
$a === foo();
$a == $b->c();
$a !== A::b();
$a === 1;
foo() === $a;
$a === $b;
A::B === $a;
$a->b === self::C;
"#,
        ),
        r#"<?php
foo() === $a;
$a == $b->c();
A::b() !== $a;
1 === $a;
foo() === $a;
$a === $b;
A::B === $a;
self::C === $a->b;
"#
    );
}

#[test]
fn require_yoda_not_always_variable_on_right() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireYodaComparisonSniff"#,
            r#"{"alwaysVariableOnRight": false}"#,
            r#"<?php
$a === foo();
$a == $b->c();
$a !== A::b();
$a === 1;
foo() === $a;
$a === $b;
A::B === $a;
$a->b === self::C;
"#,
        ),
        r#"<?php
$a === foo();
$a == $b->c();
$a !== A::b();
1 === $a;
foo() === $a;
$a === $b;
A::B === $a;
self::C === $a->b;
"#
    );
}

#[test]
fn require_null_safe_disabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullSafeObjectOperatorSniff"#,
            r#"{"enable": false}"#,
            r#"<?php
$a = $b !== null ? $b->c() : null;
if ($d !== null && $d->e() === 1) {
}
"#,
        ),
        r#"<?php
$a = $b !== null ? $b->c() : null;
if ($d !== null && $d->e() === 1) {
}
"#
    );
}

#[test]
fn require_null_safe_enabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullSafeObjectOperatorSniff"#,
            r#"{"enable": true}"#,
            r#"<?php
$a = $b !== null ? $b->c() : null;
if ($d !== null && $d->e() === 1) {
}
"#,
        ),
        r#"<?php
$a = $b?->c();
if ($d !== null && $d->e() === 1) {
}
"#
    );
}

#[test]
fn require_null_coalesce_equal_disabled() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceEqualOperatorSniff"#,
            r#"{"enable": false, "checkIfConditions": true}"#,
            r#"<?php
$a = $a ?? 1;
if ($b === null) {
    $b = 2;
}
function f($c) {
    if ($c->d['e'] === null) {
        $c->d['e'] = call(
            1,
            2
        );
    }
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g = $g ?? 3;
    }
    if (self::$h === null) {
        self::$h = [];
    }
    if ($i === null) {
        $i = $j = $j ?? 4;
    }
    if ($k === NULL) { $k = 1; }
    if ($l === null) {
        // comment
        $l = 1;
    }
    if ($m === null)
        $m = 1;
}
"#,
        ),
        r#"<?php
$a = $a ?? 1;
if ($b === null) {
    $b = 2;
}
function f($c) {
    if ($c->d['e'] === null) {
        $c->d['e'] = call(
            1,
            2
        );
    }
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g = $g ?? 3;
    }
    if (self::$h === null) {
        self::$h = [];
    }
    if ($i === null) {
        $i = $j = $j ?? 4;
    }
    if ($k === NULL) { $k = 1; }
    if ($l === null) {
        // comment
        $l = 1;
    }
    if ($m === null)
        $m = 1;
}
"#
    );
}

#[test]
fn require_null_coalesce_equal_checks_if_conditions() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceEqualOperatorSniff"#,
            r#"{"checkIfConditions": true}"#,
            r#"<?php
$a = $a ?? 1;
if ($b === null) {
    $b = 2;
}
function f($c) {
    if ($c->d['e'] === null) {
        $c->d['e'] = call(
            1,
            2
        );
    }
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g = $g ?? 3;
    }
    if (self::$h === null) {
        self::$h = [];
    }
    if ($i === null) {
        $i = $j = $j ?? 4;
    }
    if ($k === NULL) { $k = 1; }
    if ($l === null) {
        // comment
        $l = 1;
    }
    if ($m === null)
        $m = 1;
}
"#,
        ),
        r#"<?php
$a ??= 1;
$b ??= 2;
function f($c) {
    $c->d['e'] ??= call(
		1,
		2
	);
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g ??= 3;
    }
    self::$h ??= [];
    $i ??= $j ??= 4;
    $k ??= 1;
    $l ??= 1;
    if ($m === null)
        $m = 1;
}
"#
    );
}

#[test]
fn require_null_coalesce_equal_enabled_without_if_conditions() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceEqualOperatorSniff"#,
            r#"{"enable": true, "checkIfConditions": false}"#,
            r#"<?php
$a = $a ?? 1;
if ($b === null) {
    $b = 2;
}
function f($c) {
    if ($c->d['e'] === null) {
        $c->d['e'] = call(
            1,
            2
        );
    }
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g = $g ?? 3;
    }
    if (self::$h === null) {
        self::$h = [];
    }
    if ($i === null) {
        $i = $j = $j ?? 4;
    }
    if ($k === NULL) { $k = 1; }
    if ($l === null) {
        // comment
        $l = 1;
    }
    if ($m === null)
        $m = 1;
}
"#,
        ),
        r#"<?php
$a ??= 1;
if ($b === null) {
    $b = 2;
}
function f($c) {
    if ($c->d['e'] === null) {
        $c->d['e'] = call(
            1,
            2
        );
    }
    if ($c === null) {
        $c = 1;
    } else {
        $c = 2;
    }
    if ($c === null) {
        $c = 1;
        $d = 2;
    }
    if (null === $c) {
        $c = 1;
    }
    if ($g === null) {
        $g ??= 3;
    }
    if (self::$h === null) {
        self::$h = [];
    }
    if ($i === null) {
        $i = $j ??= 4;
    }
    if ($k === NULL) { $k = 1; }
    if ($l === null) {
        // comment
        $l = 1;
    }
    if ($m === null)
        $m = 1;
}
"#
    );
}

#[test]
fn require_null_coalesce_equal_if_conditions_with_tabs() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireNullCoalesceEqualOperatorSniff"#,
            r#"{"checkIfConditions": true}"#,
            r#"<?php
class A
{
	public function b()
	{
		if ($this->c === null) {
			$this->c = new C(
				1
			);
		}
		foreach ($a as $b) {
			if ($b[0] === null) {
				$b[0] = 1;
			}
		}
	}
}
"#,
        ),
        r#"<?php
class A
{
	public function b()
	{
		$this->c ??= new C(
			1
		);
		foreach ($a as $b) {
			$b[0] ??= 1;
		}
	}
}
"#
    );
}

#[test]
fn early_exit_ignores_standalone_if_in_scope() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff"#,
            r#"{"ignoreStandaloneIfInScope": true}"#,
            r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if ($a) {
        foo();
        baz();
    }
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
}
function c($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
	baz();
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if (!$a) {
		return;
	}

	foo(
		1
	);
}
function f($a) {
    bar();
    if (!$a) {
		return;
	}
	foo();
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#
    );
}

#[test]
fn early_exit_ignores_one_line_trailing_if() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff"#,
            r#"{"ignoreOneLineTrailingIf": true}"#,
            r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if ($a) {
        foo();
        baz();
    }
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
	baz();
}
function d($a) {
    foreach ($a as $b) {
        if (!$b) {
			continue;
		}

		foo(function () {
			one();
			two();
		});
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if (!$a) {
		return;
	}

	foo(
		1
	);
}
function f($a) {
    bar();
    if (!$a) {
		return;
	}
	foo();
}
function g($a) {
    while ($a) {
        if (!$a) {
			continue;
		}

		if ($b) {
			foo();
		}
    }
}
"#
    );
}

#[test]
fn early_exit_ignores_trailing_if_with_one_instruction() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff"#,
            r#"{"ignoreTrailingIfWithOneInstruction": true}"#,
            r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if ($a) {
        foo();
        baz();
    }
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
	baz();
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if (!$a) {
			continue;
		}

		if ($b) {
			foo();
		}
    }
}
"#
    );
}

#[test]
fn early_exit_ignores_all() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff"#,
            r#"{"ignoreStandaloneIfInScope": true, "ignoreOneLineTrailingIf": true, "ignoreTrailingIfWithOneInstruction": true}"#,
            r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if ($a) {
        foo();
        baz();
    }
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
	baz();
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#
    );
}

#[test]
fn early_exit_ignores_nothing() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\EarlyExitSniff"#,
            r#"{"ignoreStandaloneIfInScope": false, "ignoreOneLineTrailingIf": false, "ignoreTrailingIfWithOneInstruction": false}"#,
            r#"<?php
function a($a) {
    if ($a) {
        foo();
    }
}
function b($a) {
    bar();
    if ($a) {
        foo();
    }
}
function c($a) {
    bar();
    if ($a) {
        foo();
        baz();
    }
}
function d($a) {
    foreach ($a as $b) {
        if ($b) {
            foo(function () {
                one();
                two();
            });
        }
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if ($a) {
        foo(
            1
        );
    }
}
function f($a) {
    bar();
    if ($a) { foo(); }
}
function g($a) {
    while ($a) {
        if ($a) {
            if ($b) {
                foo();
            }
        }
    }
}
"#,
        ),
        r#"<?php
function a($a) {
    if (!$a) {
		return;
	}

	foo();
}
function b($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
}
function c($a) {
    bar();
    if (!$a) {
		return;
	}

	foo();
	baz();
}
function d($a) {
    foreach ($a as $b) {
        if (!$b) {
			continue;
		}

		foo(function () {
			one();
			two();
		});
    }
    switch ($a) {
        case 1:
            if ($a) {
                foo();
                bar();
            }
    }
}
function e($a) {
    bar();
    if (!$a) {
		return;
	}

	foo(
		1
	);
}
function f($a) {
    bar();
    if (!$a) {
		return;
	}
	foo();
}
function g($a) {
    while ($a) {
        if (!$a) {
			continue;
		}

		if (!$b) {
			continue;
		}

		foo();
    }
}
"#
    );
}

#[test]
fn require_multi_line_ternary_line_length_limit() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"lineLengthLimit": 40}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
	? 1
	: 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y
		? 'ccccccccccccccc'
		: 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_multi_line_ternary_line_length_limit_low() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"lineLengthLimit": 16}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
	? 1
	: 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y
		? 'ccccccccccccccc'
		: 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_multi_line_ternary_min_expressions_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"lineLengthLimit": 16, "minExpressionsLength": 8}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y
		? 'ccccccccccccccc'
		: 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_multi_line_ternary_min_expressions_length_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"minExpressionsLength": 40}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_multi_line_ternary_min_expressions_length_null() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"lineLengthLimit": 40, "minExpressionsLength": null}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
	? 1
	: 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y
		? 'ccccccccccccccc'
		: 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_multi_line_ternary_min_expressions_length_negative() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineTernaryOperatorSniff"#,
            r#"{"lineLengthLimit": 16, "minExpressionsLength": -5}"#,
            r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb ? 1 : 2;
function f() {
    return $somethingLong ? $this->callSomething() : $this->callSomethingElse();
}
	$x = $y ? 'ccccccccccccccc' : 'dddddddddddddddd';
"#,
        ),
        r#"<?php
$a = $b ? 1 : 2;
$aaaaaaaaaaaaaaaaaaaa = $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
	? 1
	: 2;
function f() {
    return $somethingLong
		? $this->callSomething()
		: $this->callSomethingElse();
}
	$x = $y
		? 'ccccccccccccccc'
		: 'dddddddddddddddd';
"#
    );
}

#[test]
fn require_single_line_condition_max_line_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"maxLineLength": 40}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if ($a) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif ($c || $d) {
}
while ($a && $b) {
}
do {
} while ($e && $f);
if ($aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)) {
}
"#
    );
}

#[test]
fn require_single_line_condition_no_max_line_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"maxLineLength": 0}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if ($a) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) {
} elseif ($c || $d) {
}
while ($a && $b) {
}
do {
} while ($e && $f);
if ($aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)) {
}
"#
    );
}

#[test]
fn require_single_line_condition_not_always_for_simple() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"maxLineLength": 40, "alwaysForSimpleConditions": false}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if ($a) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif ($c || $d) {
}
while ($a && $b) {
}
do {
} while ($e && $f);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#
    );
}

#[test]
fn require_single_line_condition_checks_if() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"checkedControlStructures": ["if"]}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if ($a) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb) {
} elseif ($c || $d) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if ($aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)) {
}
"#
    );
}

#[test]
fn require_single_line_condition_checks_while() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"checkedControlStructures": [" while "]}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while ($a && $b) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#
    );
}

#[test]
fn require_single_line_condition_checks_do() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"checkedControlStructures": ["do"]}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while ($e && $f);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#
    );
}

#[test]
fn require_single_line_condition_checks_nothing() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireSingleLineConditionSniff"#,
            r#"{"checkedControlStructures": []}"#,
            r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#,
        ),
        r#"<?php
if (
    $a
) {
}
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa
    && $bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
) {
} elseif (
    $c
    || $d
) {
}
while (
    $a
    && $b
) {
}
do {
} while (
    $e
    && $f
);
if (
    $aaaaaaaaaaaaaaaaaaaaaaaaaaaa->bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb($ccccccccccccccccccccccccccc)
) {
}
"#
    );
}

#[test]
fn require_multi_line_condition_min_line_length() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 30}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& (
		$bbbbbbbbbbbbbbbbbbbbbbbbb
		|| $ccccccccccccccccccccccc
	)
	and $d
) {
} elseif ($e xor $f) {
}
while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& $bbbbbbbbbbbbbbbbbbbbbbbbb
) {
}
do {
} while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	|| $bbbbbbbbbbbbbbbbbbbbbbbbb
);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_all_lengths() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 0}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if (
	$a
	&& $b
) {
}
if (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& (
		$bbbbbbbbbbbbbbbbbbbbbbbbb
		|| $ccccccccccccccccccccccc
	)
	and $d
) {
} elseif (
	$e
	xor $f
) {
}
while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& $bbbbbbbbbbbbbbbbbbbbbbbbb
) {
}
do {
} while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	|| $bbbbbbbbbbbbbbbbbbbbbbbbb
);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_operator_on_previous_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 30, "booleanOperatorOnPreviousLine": true}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if (
	$aaaaaaaaaaaaaaaaaaaaaaaaa &&
	(
		$bbbbbbbbbbbbbbbbbbbbbbbbb ||
		$ccccccccccccccccccccccc
	) and
	$d
) {
} elseif ($e xor $f) {
}
while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa &&
	$bbbbbbbbbbbbbbbbbbbbbbbbb
) {
}
do {
} while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa ||
	$bbbbbbbbbbbbbbbbbbbbbbbbb
);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_always_splits_all_parts() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"alwaysSplitAllConditionParts": true}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a
		&& $b
		&& $c
    ) {
    }
    if (
		$a
		&& $b
		|| $c
	) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_splits_all_parts_on_previous_line() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 0, "alwaysSplitAllConditionParts": true, "booleanOperatorOnPreviousLine": true}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if (
	$a &&
	$b
) {
}
if (
	$aaaaaaaaaaaaaaaaaaaaaaaaa &&
	(
		$bbbbbbbbbbbbbbbbbbbbbbbbb ||
		$ccccccccccccccccccccccc
	) and
	$d
) {
} elseif (
	$e xor
	$f
) {
}
while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa &&
	$bbbbbbbbbbbbbbbbbbbbbbbbb
) {
}
do {
} while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa ||
	$bbbbbbbbbbbbbbbbbbbbbbbbb
);
function f() {
    if (
        $a &&
		$b
        &&
		$c
    ) {
    }
    if (
		$a
        &&
		$b ||
		$c
	) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_checks_if() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 30, "checkedControlStructures": ["if"]}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& (
		$bbbbbbbbbbbbbbbbbbbbbbbbb
		|| $ccccccccccccccccccccccc
	)
	and $d
) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_checks_while() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 30, "checkedControlStructures": ["while"]}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	&& $bbbbbbbbbbbbbbbbbbbbbbbbb
) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn require_multi_line_condition_checks_do() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\RequireMultiLineConditionSniff"#,
            r#"{"minLineLength": 30, "checkedControlStructures": ["do"]}"#,
            r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while ($aaaaaaaaaaaaaaaaaaaaaaaaa || $bbbbbbbbbbbbbbbbbbbbbbbbb);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#,
        ),
        r#"<?php
if ($a && $b) {
}
if ($aaaaaaaaaaaaaaaaaaaaaaaaa && ($bbbbbbbbbbbbbbbbbbbbbbbbb || $ccccccccccccccccccccccc) and $d) {
} elseif ($e xor $f) {
}
while ($aaaaaaaaaaaaaaaaaaaaaaaaa && $bbbbbbbbbbbbbbbbbbbbbbbbb) {
}
do {
} while (
	$aaaaaaaaaaaaaaaaaaaaaaaaa
	|| $bbbbbbbbbbbbbbbbbbbbbbbbb
);
function f() {
    if (
        $a && $b
        && $c
    ) {
    }
    if ($a
        && $b || $c) {
    }
    if ($a) {
    }
}
"#
    );
}

#[test]
fn block_control_structure_spacing_lines_before() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountBefore": 2}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;


if ($a) {
    $b = 1;


    foreach ($c as $d) {

        echo $d;

    }

    $e = 1;


    while ($f) {
    }
}

$g = 1;


// comment
switch ($g) {
    case 1:
        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;


        for (;;) {
        }
    default:
        do {
        } while ($a);

        $i = 1;
}

$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_no_lines_before() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountBefore": 0}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }

    $e = 1;
    while ($f) {
    }
}

$g = 1;
// comment
switch ($g) {
    case 1:
        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);

        $i = 1;
}

$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_lines_before_first() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountBeforeFirst": 1}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;

if ($a) {
    $b = 1;

    foreach ($c as $d) {

        echo $d;

    }

    $e = 1;

    while ($f) {
    }
}

$g = 1;

// comment
switch ($g) {

    case 1:

        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;

        for (;;) {
        }
    default:

        do {
        } while ($a);

        $i = 1;
}

$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_lines_after() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountAfter": 2}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;

if ($a) {
    $b = 1;

    foreach ($c as $d) {

        echo $d;

    }


    $e = 1;

    while ($f) {
    }
}


$g = 1;

// comment
switch ($g) {
    case 1:
        try {
        } catch (E $e) {
        }


    case 2:
        $h = 1;

        for (;;) {
        }


    default:
        do {
        } while ($a);


        $i = 1;
}


$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_no_lines_after() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountAfter": 0}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;

if ($a) {
    $b = 1;

    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;

    while ($f) {
    }
}
$g = 1;

// comment
switch ($g) {
    case 1:
        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;

        for (;;) {
        }
    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_lines_after_last() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountAfterLast": 1}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;

if ($a) {
    $b = 1;

    foreach ($c as $d) {

        echo $d;

    }

    $e = 1;

    while ($f) {
    }

}

$g = 1;

// comment
switch ($g) {
    case 1:
        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;

        for (;;) {
        }

    default:
        do {
        } while ($a);

        $i = 1;

}

$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_control_structures() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"controlStructures": ["if", " foreach", "case"]}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;

if ($a) {
    $b = 1;

    foreach ($c as $d) {

        echo $d;

    }

    $e = 1;


    while ($f) {
    }
}

$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }

    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_only_default() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"controlStructures": ["default"], "linesCountBefore": 2}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }


    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_unknown_structure() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"controlStructures": ["unless"]}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#
    );
}

#[test]
fn block_control_structure_spacing_all_counts() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\BlockControlStructureSpacingSniff"#,
            r#"{"linesCountBefore": 0, "linesCountBeforeFirst": 2, "linesCountAfter": 3, "linesCountAfterLast": 1}"#,
            r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }
    $e = 1;


    while ($f) {
    }
}
$g = 1;
// comment
switch ($g) {
    case 1:

        try {
        } catch (E $e) {
        }
    case 2:
        $h = 1;
        for (;;) {
        }

    default:
        do {
        } while ($a);
        $i = 1;
}
$j = 1;
"#,
        ),
        r#"<?php

$a = 1;
if ($a) {
    $b = 1;
    foreach ($c as $d) {

        echo $d;

    }



    $e = 1;
    while ($f) {
    }

}



$g = 1;
// comment
switch ($g) {


    case 1:


        try {
        } catch (E $e) {
        }



    case 2:
        $h = 1;
        for (;;) {
        }



    default:


        do {
        } while ($a);



        $i = 1;

}



$j = 1;
"#
    );
}

#[test]
fn jump_statements_spacing_lines_before() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountBefore": 2}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;


    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;


            continue;
        }
        echo 2;


        break;
    }


    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;


            break;
        case 3:
            return 3;
        default:
            echo 4;


            return 4;
    }


    yield 1;
    yield 2;

    yield from $a;


    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_no_lines_before() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountBefore": 0}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;
        break;
    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;
            return 4;
    }
    yield 1;
    yield 2;
    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_lines_before_first() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountBeforeFirst": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;
        case 2:
            echo 2;

            break;
        case 3:

            return 3;
        default:
            echo 4;

            return 4;
    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_lines_after() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountAfter": 2}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;

            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;
    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;


    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_lines_after_last() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountAfterLast": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;

}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;

        }
        echo 2;

        break;

    }

    throw new E();

}
function c($a) {
    switch ($a) {
        case 1:
            return 1;

        case 2:
            echo 2;

            break;

        case 3:
            return 3;

        default:
            echo 4;

            return 4;

    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_before_first_in_case() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountBeforeWhenFirstInCaseOrDefault": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;
        case 2:
            echo 2;

            break;
        case 3:

            return 3;
        default:
            echo 4;

            return 4;
    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_before_first_in_case_zero() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountBeforeFirst": 2, "linesCountBeforeWhenFirstInCaseOrDefault": 0}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;

            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;
    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_after_last_in_case() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountAfterWhenLastInCaseOrDefault": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;

        case 2:
            echo 2;

            break;

        case 3:
            return 3;

        default:
            echo 4;

            return 4;

    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_after_last_in_last_case() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountAfterWhenLastInLastCaseOrDefault": 2}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;

            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;


    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_after_last_in_both_cases() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"linesCountAfterWhenLastInCaseOrDefault": 2, "linesCountAfterWhenLastInLastCaseOrDefault": 0, "linesCountAfterLast": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;

}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;

        }
        echo 2;

        break;

    }

    throw new E();

}
function c($a) {
    switch ($a) {
        case 1:
            return 1;


        case 2:
            echo 2;

            break;


        case 3:
            return 3;


        default:
            echo 4;

            return 4;
    }

    yield 1;
    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_no_yield_stacking() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"allowSingleLineYieldStacking": false}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;

    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;

            continue;
        }
        echo 2;

        break;
    }

    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;

            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;
    }

    yield 1;

    yield 2;

    yield from $a;

    goto end;

    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_jump_statements() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"jumpStatements": ["return", "yield"], "linesCountBefore": 2}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;


    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:
            return 1;
        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;


            return 4;
    }


    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_yield_from_only() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"jumpStatements": ["yield_from"], "linesCountBefore": 2, "linesCountAfter": 2}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;


    yield from $a;


    goto end;
    end:
    echo 1;
}
"#
    );
}

#[test]
fn jump_statements_spacing_goto_and_throw() {
    assert_eq!(
        fix(
            r#"SlevomatCodingStandard\Sniffs\ControlStructures\JumpStatementsSpacingSniff"#,
            r#"{"jumpStatements": ["goto", "throw"], "linesCountBefore": 0, "linesCountAfterLast": 1}"#,
            r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();
}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;
    end:
    echo 1;
}
"#,
        ),
        r#"<?php
function a($a) {
    $b = 1;
    return $b;
}
function b($a) {

    foreach ($a as $c) {
        if ($c) {
            echo 1;
            continue;
        }
        echo 2;


        break;

    }
    throw new E();

}
function c($a) {
    switch ($a) {
        case 1:

            return 1;

        case 2:
            echo 2;
            break;
        case 3:
            return 3;
        default:
            echo 4;

            return 4;

    }
    yield 1;
    yield 2;

    yield from $a;
    goto end;

    end:
    echo 1;
}
"#
    );
}
