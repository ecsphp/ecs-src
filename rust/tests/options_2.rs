//! Rule options, with the outputs blink gives for them.

use ecs_rust::ecs_config::read;
use ecs_rust::stream::Stream;

fn fix(class: &str, config: &str, source: &str) -> String {
    let json = format!(
        r#"{{"rules": [{{"class": {}, "config": {config}}}]}}"#,
        json_string(class)
    );
    let config = read(&json).unwrap();
    assert!(config.ignored_options.is_empty(), "{class} ignores {json}");
    let mut s = Stream::from_source(source.as_bytes());
    for fixer in &config.fixers {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    String::from_utf8(s.render()).unwrap()
}

fn json_string(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\"))
}

#[test]
fn php_unit_method_casing_1() {
    let source = r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase
{
    public function testFooBar() {}
    public function test_baz_qux() {}
    /** @depends testFooBar */
    public function testHTTPClient() {}
    #[Test]
    public function itWorks() {}
}
"#;
    let expected = r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase
{
    public function test_foo_bar() {}
    public function test_baz_qux() {}
    /** @depends test_foo_bar */
    public function test_http_client() {}
    #[Test]
    public function it_works() {}
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitMethodCasingFixer"#,
            r#"{"case": "snake_case"}"#,
            source
        ),
        expected
    );
}

#[test]
fn php_unit_method_casing_2() {
    let source = r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase
{
    public function testFooBar() {}
    public function test_baz_qux() {}
    /** @depends testFooBar */
    public function testHTTPClient() {}
    #[Test]
    public function itWorks() {}
}
"#;
    let expected = r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase
{
    public function testFooBar() {}
    public function testBazQux() {}
    /** @depends testFooBar */
    public function testHTTPClient() {}
    #[Test]
    public function itWorks() {}
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitMethodCasingFixer"#,
            r#"{"case": "camel_case"}"#,
            source
        ),
        expected
    );
}

#[test]
fn php_unit_method_casing_snake_1() {
    let source = r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase
{
    public function testHTTPClientWorks() {}
    /**
     * @depends testHTTPClientWorks
     */
    public function testABC() {}
    public function test_already() {}
}
"#;
    let expected = r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase
{
    public function test_http_client_works() {}
    /**
     * @depends test_http_client_works
     */
    public function test_abc() {}
    public function test_already() {}
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitMethodCasingFixer"#,
            r#"{"case": "snake_case"}"#,
            source
        ),
        expected
    );
}

#[test]
fn php_unit_method_casing_snake_2() {
    let source = r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase
{
    public function test_converts_to_ALLOW() {}
    public function testTaken() {}
    public function test_taken() {}
}
"#;
    let expected = r#"<?php
class FooTest extends \PHPUnit\Framework\TestCase
{
    public function test_converts_to_allow() {}
    public function testTaken() {}
    public function test_taken() {}
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\PhpUnit\PhpUnitMethodCasingFixer"#,
            r#"{"case": "snake_case"}"#,
            source
        ),
        expected
    );
}

#[test]
fn single_line_comment_style_1() {
    let source = r#"<?php
# hash
$a = 1; /* star */
/* only */
/** doc */
#[Attr]
function f() {}
"#;
    let expected = r#"<?php
// hash
$a = 1; /* star */
/* only */
/** doc */
#[Attr]
function f() {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Comment\SingleLineCommentStyleFixer"#,
            r#"{"comment_types": ["hash"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn single_line_comment_style_2() {
    let source = r#"<?php
# hash
$a = 1; /* star */
/* only */
/** doc */
#[Attr]
function f() {}
"#;
    let expected = r#"<?php
# hash
$a = 1; // star
// only
/** doc */
#[Attr]
function f() {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Comment\SingleLineCommentStyleFixer"#,
            r#"{"comment_types": ["asterisk"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn single_line_comment_style_3() {
    let source = r#"<?php
# hash
$a = 1; /* star */
/* only */
/** doc */
#[Attr]
function f() {}
"#;
    let expected = r#"<?php
# hash
$a = 1; /* star */
/* only */
/** doc */
#[Attr]
function f() {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Comment\SingleLineCommentStyleFixer"#,
            r#"{"comment_types": []}"#,
            source
        ),
        expected
    );
}

#[test]
fn single_line_comment_style_4() {
    let source = r#"<?php
# hash
$a = 1; /* star */
/* only */
/** doc */
#[Attr]
function f() {}
"#;
    let expected = r#"<?php
// hash
$a = 1; // star
// only
/** doc */
#[Attr]
function f() {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Comment\SingleLineCommentStyleFixer"#,
            r#"{"comment_types": ["hash", "asterisk"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn yoda_style_1() {
    let source = r#"<?php
if ($a === null) {}
if (null === $b) {}
if ($c == 5 && 3 != $d) {}
if ($e < 3 || 4 >= $f) {}
$x = 1 === $g;
if (strlen($h) === 0) {}
if (0 === count($i)) {}
if ($j->k() == 'x') {}
if (($l + 1) === 2) {}
if (2 === ($m)) {}
if ('a' !== $n['o']) {}
"#;
    let expected = r#"<?php
if ($a === null) {}
if ($b === null) {}
if ($c == 5 && $d != 3) {}
if ($e < 3 || $f <= 4) {}
$x = $g === 1;
if (strlen($h) === 0) {}
if (count($i) === 0) {}
if ($j->k() == 'x') {}
if (($l + 1) === 2) {}
if (2 === ($m)) {}
if ($n['o'] !== 'a') {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\YodaStyleFixer"#,
            r#"{"equal": false, "identical": false, "less_and_greater": false}"#,
            source
        ),
        expected
    );
}

#[test]
fn yoda_style_2() {
    let source = r#"<?php
if ($a === null) {}
if (null === $b) {}
if ($c == 5 && 3 != $d) {}
if ($e < 3 || 4 >= $f) {}
$x = 1 === $g;
if (strlen($h) === 0) {}
if (0 === count($i)) {}
if ($j->k() == 'x') {}
if (($l + 1) === 2) {}
if (2 === ($m)) {}
if ('a' !== $n['o']) {}
"#;
    let expected = r#"<?php
if (null === $a) {}
if (null === $b) {}
if (5 == $c && 3 != $d) {}
if (3 > $e || 4 >= $f) {}
$x = 1 === $g;
if (0 === strlen($h)) {}
if (0 === count($i)) {}
if ('x' == $j->k()) {}
if (($l + 1) === 2) {}
if (2 === ($m)) {}
if ('a' !== $n['o']) {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\YodaStyleFixer"#,
            r#"{"equal": true, "identical": true, "less_and_greater": true}"#,
            source
        ),
        expected
    );
}

#[test]
fn yoda_style_3() {
    let source = r#"<?php
if ($a === null) {}
if (null === $b) {}
if ($c == 5 && 3 != $d) {}
if ($e < 3 || 4 >= $f) {}
$x = 1 === $g;
if (strlen($h) === 0) {}
if (0 === count($i)) {}
if ($j->k() == 'x') {}
if (($l + 1) === 2) {}
if (2 === ($m)) {}
if ('a' !== $n['o']) {}
"#;
    let expected = r#"<?php
if ($a === null) {}
if ($b === null) {}
if ($c == 5 && 3 != $d) {}
if (3 > $e || 4 >= $f) {}
$x = $g === 1;
if (strlen($h) === 0) {}
if (0 === count($i)) {}
if ($j->k() == 'x') {}
if (($l + 1) === 2) {}
if (($m) === 2) {}
if ($n['o'] !== 'a') {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\YodaStyleFixer"#,
            r#"{"equal": null, "identical": false, "less_and_greater": true, "always_move_variable": true}"#,
            source
        ),
        expected
    );
}

#[test]
fn yoda_style_4() {
    let source = r#"<?php
if ($a === null) {}
if (null === $b) {}
if ($c == 5 && 3 != $d) {}
if ($e < 3 || 4 >= $f) {}
$x = 1 === $g;
if (strlen($h) === 0) {}
if (0 === count($i)) {}
if ($j->k() == 'x') {}
if (($l + 1) === 2) {}
if (2 === ($m)) {}
if ('a' !== $n['o']) {}
"#;
    let expected = r#"<?php
if ($a === null) {}
if ($b === null) {}
if ($c == 5 && $d != 3) {}
if ($e < 3 || $f <= 4) {}
$x = $g === 1;
if (strlen($h) === 0) {}
if (0 === count($i)) {}
if ($j->k() == 'x') {}
if (($l + 1) === 2) {}
if (($m) === 2) {}
if ($n['o'] !== 'a') {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\YodaStyleFixer"#,
            r#"{"equal": false, "identical": false, "less_and_greater": false, "always_move_variable": true}"#,
            source
        ),
        expected
    );
}

#[test]
fn yoda_style_5() {
    let source = r#"<?php
if ($a === null) {}
if (null === $b) {}
if ($c == 5 && 3 != $d) {}
if ($e < 3 || 4 >= $f) {}
$x = 1 === $g;
if (strlen($h) === 0) {}
if (0 === count($i)) {}
if ($j->k() == 'x') {}
if (($l + 1) === 2) {}
if (2 === ($m)) {}
if ('a' !== $n['o']) {}
"#;
    let expected = r#"<?php
if (null === $a) {}
if (null === $b) {}
if (5 == $c && 3 != $d) {}
if ($e < 3 || 4 >= $f) {}
$x = 1 === $g;
if (strlen($h) === 0) {}
if (0 === count($i)) {}
if ($j->k() == 'x') {}
if (2 === ($l + 1)) {}
if (2 === ($m)) {}
if ('a' !== $n['o']) {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\YodaStyleFixer"#,
            r#"{"always_move_variable": true}"#,
            source
        ),
        expected
    );
}

#[test]
fn modifier_keywords_1() {
    let source = r#"<?php
class A
{
    var $a;
    static public $b;
    const C = 1;
    function f() {}
    final static protected function g() {}
    public function __construct(readonly int $x) {}
}
"#;
    let expected = r#"<?php
class A
{
    public $a;
    public static $b;
    public const C = 1;
    public function f() {}
    final protected static function g() {}
    public function __construct(public readonly int $x) {}
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\ModifierKeywordsFixer"#,
            r#"{"elements": ["const", "method", "property"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn modifier_keywords_2() {
    let source = r#"<?php
class A
{
    var $a;
    static public $b;
    const C = 1;
    function f() {}
    final static protected function g() {}
    public function __construct(readonly int $x) {}
}
"#;
    let expected = r#"<?php
class A
{
    public $a;
    public static $b;
    const C = 1;
    function f() {}
    final static protected function g() {}
    public function __construct(public readonly int $x) {}
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\ModifierKeywordsFixer"#,
            r#"{"elements": ["property"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn modifier_keywords_3() {
    let source = r#"<?php
class A
{
    var $a;
    static public $b;
    const C = 1;
    function f() {}
    final static protected function g() {}
    public function __construct(readonly int $x) {}
}
"#;
    let expected = r#"<?php
class A
{
    var $a;
    static public $b;
    public const C = 1;
    public function f() {}
    final protected static function g() {}
    public function __construct(readonly int $x) {}
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\ModifierKeywordsFixer"#,
            r#"{"elements": ["const", "method"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn modifier_keywords_4() {
    let source = r#"<?php
class A
{
    var $a;
    static public $b;
    const C = 1;
    function f() {}
    final static protected function g() {}
    public function __construct(readonly int $x) {}
}
"#;
    let expected = r#"<?php
class A
{
    var $a;
    static public $b;
    const C = 1;
    function f() {}
    final static protected function g() {}
    public function __construct(readonly int $x) {}
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\ModifierKeywordsFixer"#,
            r#"{"elements": []}"#,
            source
        ),
        expected
    );
}

#[test]
fn no_extra_blank_lines_1() {
    let source = r#"<?php
use A;

use B;
class C
{
    use T;

    use U;


    public function f()
    {

        $a = [

            1,

        ];
        foo(

            1

        );
        throw new E();

        return 1;

    }

    #[Attr]

    public function g()
    {
        switch ($a) {
            case 1:
                break;

            default:
                continue;

        }
    }
}
"#;
    let expected = r#"<?php
use A;
use B;
class C
{
    use T;

    use U;

    public function f()
    {

        $a = [

            1,

        ];
        foo(

            1

        );
        throw new E();
        return 1;

    }

    #[Attr]

    public function g()
    {
        switch ($a) {
            case 1:
                break;

            default:
                continue;

        }
    }
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["extra", "throw", "use"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn no_extra_blank_lines_2() {
    let source = r#"<?php
use A;

use B;
class C
{
    use T;

    use U;


    public function f()
    {

        $a = [

            1,

        ];
        foo(

            1

        );
        throw new E();

        return 1;

    }

    #[Attr]

    public function g()
    {
        switch ($a) {
            case 1:
                break;

            default:
                continue;

        }
    }
}
"#;
    let expected = r#"<?php
use A;

use B;
class C
{
    use T;
    use U;


    public function f()
    {

        $a = [

            1,

        ];
        foo(

            1

        );
        throw new E();

        return 1;
    }

    #[Attr]
    public function g()
    {
        switch ($a) {
            case 1:
                break;
            default:
                continue;
        }
    }
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["return", "break", "continue", "switch", "use_trait", "attribute"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn no_extra_blank_lines_3() {
    let source = r#"<?php
use A;

use B;
class C
{
    use T;

    use U;


    public function f()
    {

        $a = [

            1,

        ];
        foo(

            1

        );
        throw new E();

        return 1;

    }

    #[Attr]

    public function g()
    {
        switch ($a) {
            case 1:
                break;

            default:
                continue;

        }
    }
}
"#;
    let expected = r#"<?php
use A;

use B;
class C
{
    use T;

    use U;


    public function f()
    {
        $a = [
            1,
        ];
        foo(
            1
        );
        throw new E();

        return 1;
    }

    #[Attr]

    public function g()
    {
        switch ($a) {
            case 1:
                break;

            default:
                continue;
        }
    }
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": ["curly_brace_block", "parenthesis_brace_block", "square_brace_block"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn no_extra_blank_lines_4() {
    let source = r#"<?php
use A;

use B;
class C
{
    use T;

    use U;


    public function f()
    {

        $a = [

            1,

        ];
        foo(

            1

        );
        throw new E();

        return 1;

    }

    #[Attr]

    public function g()
    {
        switch ($a) {
            case 1:
                break;

            default:
                continue;

        }
    }
}
"#;
    let expected = r#"<?php
use A;

use B;
class C
{
    use T;

    use U;


    public function f()
    {

        $a = [

            1,

        ];
        foo(

            1

        );
        throw new E();

        return 1;

    }

    #[Attr]

    public function g()
    {
        switch ($a) {
            case 1:
                break;

            default:
                continue;

        }
    }
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Whitespace\NoExtraBlankLinesFixer"#,
            r#"{"tokens": []}"#,
            source
        ),
        expected
    );
}

#[test]
fn no_trailing_comma_in_singleline_1() {
    let source = r#"<?php
use Foo\{A, B, };
$a = [1, 2, ];
$b = array(1, 2,);
[$c, $d, ] = $e;
list($f, $g, ) = $h;
foo(1, 2, );
$i->j(3, );
$k = function ($l, ) {};
#[Attr(1, )]
class M {}
"#;
    let expected = r#"<?php
use Foo\{A, B};
$a = [1, 2];
$b = array(1, 2);
[$c, $d] = $e;
list($f, $g) = $h;
foo(1, 2);
$i->j(3);
$k = function ($l, ) {};
#[Attr(1, )]
class M {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer"#,
            r#"{"elements": ["arguments", "array_destructuring", "array", "group_import"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn no_trailing_comma_in_singleline_2() {
    let source = r#"<?php
use Foo\{A, B, };
$a = [1, 2, ];
$b = array(1, 2,);
[$c, $d, ] = $e;
list($f, $g, ) = $h;
foo(1, 2, );
$i->j(3, );
$k = function ($l, ) {};
#[Attr(1, )]
class M {}
"#;
    let expected = r#"<?php
use Foo\{A, B, };
$a = [1, 2];
$b = array(1, 2);
[$c, $d, ] = $e;
list($f, $g, ) = $h;
foo(1, 2, );
$i->j(3, );
$k = function ($l, ) {};
#[Attr(1, )]
class M {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer"#,
            r#"{"elements": ["array"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn no_trailing_comma_in_singleline_3() {
    let source = r#"<?php
use Foo\{A, B, };
$a = [1, 2, ];
$b = array(1, 2,);
[$c, $d, ] = $e;
list($f, $g, ) = $h;
foo(1, 2, );
$i->j(3, );
$k = function ($l, ) {};
#[Attr(1, )]
class M {}
"#;
    let expected = r#"<?php
use Foo\{A, B};
$a = [1, 2, ];
$b = array(1, 2,);
[$c, $d, ] = $e;
list($f, $g, ) = $h;
foo(1, 2);
$i->j(3);
$k = function ($l, ) {};
#[Attr(1, )]
class M {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer"#,
            r#"{"elements": ["arguments", "group_import"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn no_trailing_comma_in_singleline_4() {
    let source = r#"<?php
use Foo\{A, B, };
$a = [1, 2, ];
$b = array(1, 2,);
[$c, $d, ] = $e;
list($f, $g, ) = $h;
foo(1, 2, );
$i->j(3, );
$k = function ($l, ) {};
#[Attr(1, )]
class M {}
"#;
    let expected = r#"<?php
use Foo\{A, B, };
$a = [1, 2, ];
$b = array(1, 2,);
[$c, $d] = $e;
list($f, $g) = $h;
foo(1, 2, );
$i->j(3, );
$k = function ($l, ) {};
#[Attr(1, )]
class M {}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer"#,
            r#"{"elements": ["array_destructuring"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_types_1() {
    let source = r#"<?php
class A {
    private null|int|Bar $a;
    public function f(string|null|\Zed|abc $x, B&A $y): int|null|Foo|foo { }
}
"#;
    let expected = r#"<?php
class A {
    private int|Bar|null $a;
    public function f(string|\Zed|abc|null $x, B&A $y): int|Foo|foo|null { }
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedTypesFixer"#,
            r#"{"null_adjustment": "always_last", "sort_algorithm": "none"}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_types_2() {
    let source = r#"<?php
class A {
    private null|int|Bar $a;
    public function f(string|null|\Zed|abc $x, B&A $y): int|null|Foo|foo { }
}
"#;
    let expected = r#"<?php
class A {
    private Bar|int|null $a;
    public function f(abc|null|string|\Zed $x, A&B $y): Foo|foo|int|null { }
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedTypesFixer"#,
            r#"{"null_adjustment": "none", "sort_algorithm": "alpha"}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_types_3() {
    let source = r#"<?php
class A {
    private null|int|Bar $a;
    public function f(string|null|\Zed|abc $x, B&A $y): int|null|Foo|foo { }
}
"#;
    let expected = r#"<?php
class A {
    private Bar|int|null $a;
    public function f(\Zed|abc|string|null $x, A&B $y): Foo|foo|int|null { }
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedTypesFixer"#,
            r#"{"null_adjustment": "always_last", "case_sensitive": true}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_types_4() {
    let source = r#"<?php
class A {
    private null|int|Bar $a;
    public function f(string|null|\Zed|abc $x, B&A $y): int|null|Foo|foo { }
}
"#;
    let expected = r#"<?php
class A {
    private null|int|Bar $a;
    public function f(string|null|\Zed|abc $x, B&A $y): int|null|Foo|foo { }
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedTypesFixer"#,
            r#"{"sort_algorithm": "none", "null_adjustment": "none"}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_types_5() {
    let source = r#"<?php
class A {
    private null|int|Bar $a;
    public function f(string|null|\Zed|abc $x, B&A $y): int|null|Foo|foo { }
}
"#;
    let expected = r#"<?php
class A {
    private null|Bar|int $a;
    public function f(null|\Zed|abc|string $x, A&B $y): null|Foo|foo|int { }
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedTypesFixer"#,
            r#"{"case_sensitive": true}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_imports_1() {
    let source = r#"<?php
namespace X;
use function Zed\b;
use Foo\LongerName;
use const A\C;
use foo\Bar;
use Abc as Z;
use function a\a;
use Foo\Bar\Baz;
"#;
    let expected = r#"<?php
namespace X;
use Abc as Z;
use foo\Bar;
use Foo\Bar\Baz;
use Foo\LongerName;
use function a\a;
use function Zed\b;
use const A\C;
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\OrderedImportsFixer"#,
            r#"{"imports_order": ["class", "function", "const"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_imports_2() {
    let source = r#"<?php
namespace X;
use function Zed\b;
use Foo\LongerName;
use const A\C;
use foo\Bar;
use Abc as Z;
use function a\a;
use Foo\Bar\Baz;
"#;
    let expected = r#"<?php
namespace X;
use const A\C;
use Abc as Z;
use foo\Bar;
use Foo\Bar\Baz;
use Foo\LongerName;
use function a\a;
use function Zed\b;
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\OrderedImportsFixer"#,
            r#"{"imports_order": ["const", "class", "function"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_imports_3() {
    let source = r#"<?php
namespace X;
use function Zed\b;
use Foo\LongerName;
use const A\C;
use foo\Bar;
use Abc as Z;
use function a\a;
use Foo\Bar\Baz;
"#;
    let expected = r#"<?php
namespace X;
use foo\Bar;
use Abc as Z;
use const A\C;
use Foo\Bar\Baz;
use function a\a;
use Foo\LongerName;
use function Zed\b;
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\OrderedImportsFixer"#,
            r#"{"sort_algorithm": "length"}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_imports_4() {
    let source = r#"<?php
namespace X;
use function Zed\b;
use Foo\LongerName;
use const A\C;
use foo\Bar;
use Abc as Z;
use function a\a;
use Foo\Bar\Baz;
"#;
    let expected = r#"<?php
namespace X;
use function Zed\b;
use function a\a;
use const A\C;
use Foo\LongerName;
use foo\Bar;
use Abc as Z;
use Foo\Bar\Baz;
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\OrderedImportsFixer"#,
            r#"{"sort_algorithm": "none", "imports_order": ["function", "const", "class"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_imports_5() {
    let source = r#"<?php
namespace X;
use function Zed\b;
use Foo\LongerName;
use const A\C;
use foo\Bar;
use Abc as Z;
use function a\a;
use Foo\Bar\Baz;
"#;
    let expected = r#"<?php
namespace X;
use const A\C;
use Abc as Z;
use Foo\Bar\Baz;
use Foo\LongerName;
use function Zed\b;
use function a\a;
use foo\Bar;
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Import\OrderedImportsFixer"#,
            r#"{"case_sensitive": true, "imports_order": null}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_class_elements_1() {
    let source = r#"<?php
class FooTest extends TestCase
{
    public function zed() {}
    private static $b;
    const B = 1;
    use T;
    protected function tearDown(): void {}
    public static function make() {}
    public readonly int $r;
    abstract protected function abs();
    protected function setUp(): void {}
    private int $a;
    public function __construct() {}
    public function __toString() {}
    private const int A = 2;
    public function alpha() {}
}
"#;
    let expected = r#"<?php
class FooTest extends TestCase
{
    use T;
    public function zed() {}
    private static $b;
    const B = 1;
    protected function tearDown(): void {}
    public static function make() {}
    public readonly int $r;
    abstract protected function abs();
    protected function setUp(): void {}
    private int $a;
    public function __construct() {}
    public function __toString() {}
    private const int A = 2;
    public function alpha() {}
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedClassElementsFixer"#,
            r#"{"order": ["use_trait"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_class_elements_2() {
    let source = r#"<?php
class FooTest extends TestCase
{
    public function zed() {}
    private static $b;
    const B = 1;
    use T;
    protected function tearDown(): void {}
    public static function make() {}
    public readonly int $r;
    abstract protected function abs();
    protected function setUp(): void {}
    private int $a;
    public function __construct() {}
    public function __toString() {}
    private const int A = 2;
    public function alpha() {}
}
"#;
    let expected = r#"<?php
class FooTest extends TestCase
{
    use T;
    const B = 1;
    private const int A = 2;
    public readonly int $r;
    private int $a;
    private static $b;
    public function __construct() {}
    public function __toString() {}
    protected function setUp(): void {}
    protected function tearDown(): void {}
    public function alpha() {}
    public static function make() {}
    public function zed() {}
    abstract protected function abs();
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedClassElementsFixer"#,
            r#"{"sort_algorithm": "alpha"}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_class_elements_3() {
    let source = r#"<?php
class FooTest extends TestCase
{
    public function zed() {}
    private static $b;
    const B = 1;
    use T;
    protected function tearDown(): void {}
    public static function make() {}
    public readonly int $r;
    abstract protected function abs();
    protected function setUp(): void {}
    private int $a;
    public function __construct() {}
    public function __toString() {}
    private const int A = 2;
    public function alpha() {}
}
"#;
    let expected = r#"<?php
class FooTest extends TestCase
{
    public static function make() {}
    private static $b;
    public function zed() {}
    protected function setUp(): void {}
    protected function tearDown(): void {}
    private const int A = 2;
    const B = 1;
    private int $a;
    public readonly int $r;
    public function __construct() {}
    public function __toString() {}
    abstract protected function abs();
    public function alpha() {}
    use T;
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedClassElementsFixer"#,
            r#"{"order": ["method_public_static", "property_static", "method:zed", "phpunit", "constant", "property", "construct", "method"], "sort_algorithm": "alpha", "case_sensitive": true}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_class_elements_4() {
    let source = r#"<?php
class FooTest extends TestCase
{
    public function zed() {}
    private static $b;
    const B = 1;
    use T;
    protected function tearDown(): void {}
    public static function make() {}
    public readonly int $r;
    abstract protected function abs();
    protected function setUp(): void {}
    private int $a;
    public function __construct() {}
    public function __toString() {}
    private const int A = 2;
    public function alpha() {}
}
"#;
    let expected = r#"<?php
class FooTest extends TestCase
{
    use T;
    const B = 1;
    private const int A = 2;
    public readonly int $r;
    private static $b;
    private int $a;
    abstract protected function abs();
    public function __toString() {}
    public function zed() {}
    protected function tearDown(): void {}
    public static function make() {}
    protected function setUp(): void {}
    public function __construct() {}
    public function alpha() {}
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedClassElementsFixer"#,
            r#"{"order": ["use_trait", "constant", "property_readonly", "property", "method_abstract", "magic", "method"]}"#,
            source
        ),
        expected
    );
}

#[test]
fn ordered_class_elements_5() {
    let source = r#"<?php
class FooTest extends TestCase
{
    public function zed() {}
    private static $b;
    const B = 1;
    use T;
    protected function tearDown(): void {}
    public static function make() {}
    public readonly int $r;
    abstract protected function abs();
    protected function setUp(): void {}
    private int $a;
    public function __construct() {}
    public function __toString() {}
    private const int A = 2;
    public function alpha() {}
}
"#;
    let expected = r#"<?php
class FooTest extends TestCase
{
    use T;
    const B = 1;
    private const int A = 2;
    public readonly int $r;
    private static $b;
    private int $a;
    public function __construct() {}
    public function __toString() {}
    protected function setUp(): void {}
    protected function tearDown(): void {}
    public function zed() {}
    public static function make() {}
    public function alpha() {}
    abstract protected function abs();
}
"#;
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedClassElementsFixer"#,
            r#"{"order": []}"#,
            source
        ),
        expected
    );
}
