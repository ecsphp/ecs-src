//! What sniffs cannot fix, where the fixtures of PHP_CodeSniffer have no case for
//! it. The expected errors come from the PHP sniffs.

use std::path::Path;

use ecs_rust::rules;
use ecs_rust::runner::find_errors;

fn assert_errors(sniff: &str, code: &str, want: &[(usize, &str, &str)]) {
    let name = format!(r"PHP_CodeSniffer\Standards\{sniff}Sniff");
    let rule = rules::all().into_iter().find(|rule| rule.name() == name);
    let errors = find_errors(&[rule.unwrap()], code.as_bytes(), Path::new("a.php"));
    let mut got: Vec<_> = errors
        .iter()
        .map(|e| {
            (
                e.line,
                e.checker.rsplit('.').next().unwrap(),
                e.message.as_str(),
            )
        })
        .collect();
    got.sort();
    assert_eq!(got, want);
}

#[test]
fn declare_statement() {
    assert_errors(
        r"PSR12\Sniffs\Files\DeclareStatement",
        r##"<?php
declare(strict_types=/* c */1);
declare(strict_types=1/* c */);
declare /* a */ (strict_types=1);
declare(ticks=1) /* c */ {
    a();
}
declare(ticks=1) // x
{
    a();
}
declare(ticks=1): a(); enddeclare;
"##,
        &[
            (
                2,
                "SpaceFoundBeforeDirectiveValue",
                "Expected no space between equal sign and the directive value in a declare statement",
            ),
            (
                3,
                "SpaceFoundAfterDirectiveValue",
                "Expected no space between the directive value and closing parenthesis in a declare statement",
            ),
            (
                4,
                "SpaceFoundAfterDeclare",
                "Expected no space between declare keyword and opening parenthesis in a declare statement",
            ),
            (
                5,
                "ExtraSpaceFoundAfterBracket",
                "Expected one space between closing parenthesis and opening curly bracket in a declare statement",
            ),
            (
                5,
                "SpaceFoundBeforeSemicolon",
                "Expected no space between the closing parenthesis and the semicolon in a declare statement",
            ),
            (
                8,
                "SpaceFoundBeforeSemicolon",
                "Expected no space between the closing parenthesis and the semicolon in a declare statement",
            ),
            (
                9,
                "ExtraSpaceFoundAfterBracket",
                "Expected one space between closing parenthesis and opening curly bracket in a declare statement",
            ),
            (
                12,
                "SpaceFoundBeforeSemicolon",
                "Expected no space between the closing parenthesis and the semicolon in a declare statement",
            ),
        ],
    );
}

#[test]
fn file_header_order() {
    assert_errors(
        r"PSR12\Sniffs\Files\FileHeader",
        r##"<?php

use A;

use function b;

use C;

namespace X;

declare(strict_types=1);
"##,
        &[
            (
                7,
                "IncorrectGrouping",
                "Similar statements must be grouped together inside header blocks; the first \"use\" statement was found on line 3",
            ),
            (
                9,
                "IncorrectOrder",
                "The namespace declaration must follow the declare statements in the file header",
            ),
            (
                11,
                "IncorrectOrder",
                "The declare statements must follow the opening PHP tag in the file header",
            ),
        ],
    );
}

#[test]
fn file_header_groups() {
    assert_errors(
        r"PSR12\Sniffs\Files\FileHeader",
        r##"<?php

use const Q;

/** doc */

use function b;

namespace A;

use Z;

use const R;

class A {}
"##,
        &[
            (
                5,
                "IncorrectOrder",
                "The file-level docblock must follow the opening PHP tag in the file header",
            ),
            (
                9,
                "IncorrectOrder",
                "The namespace declaration must follow the file-level docblock in the file header",
            ),
            (
                13,
                "IncorrectGrouping",
                "Similar statements must be grouped together inside header blocks; the first \"use const\" statement was found on line 3",
            ),
        ],
    );
}

#[test]
fn file_header_behind_hashbang() {
    assert_errors(
        r"PSR12\Sniffs\Files\FileHeader",
        r##"#!/usr/bin/env php
<?php

declare(strict_types=1);

namespace A;
"##,
        &[],
    );
}

#[test]
fn file_header_behind_html() {
    assert_errors(
        r"PSR12\Sniffs\Files\FileHeader",
        r##"<b>x</b>
<?php

declare(strict_types=1);

namespace A;
"##,
        &[(
            2,
            "HeaderPosition",
            "The file header must be the first content in the file",
        )],
    );
}

#[test]
fn nullable_type() {
    assert_errors(
        r"PSR12\Sniffs\Functions\NullableTypeDeclaration",
        r##"<?php
function a(? /* c */ int $a, ?int $b, ? // x
 string $c): ? /* z */ static {}
class A { public ? /* c */ array $a; public ?self $b; public ?namespace\Foo $c; public ?\Foo $d; function b(): ?parent {} }
$a = $b ? /* c */ 1 : 2;
$f = fn(? /* c */ callable $x): ?array => $x ? : 1;
"##,
        &[
            (
                2,
                "UnexpectedCharactersFound",
                "There must not be a space between the question mark and the type in nullable type declarations",
            ),
            (
                2,
                "UnexpectedCharactersFound",
                "There must not be a space between the question mark and the type in nullable type declarations",
            ),
            (
                3,
                "UnexpectedCharactersFound",
                "There must not be a space between the question mark and the type in nullable type declarations",
            ),
            (
                4,
                "UnexpectedCharactersFound",
                "There must not be a space between the question mark and the type in nullable type declarations",
            ),
            (
                6,
                "UnexpectedCharactersFound",
                "There must not be a space between the question mark and the type in nullable type declarations",
            ),
        ],
    );
}

#[test]
fn return_type() {
    assert_errors(
        r"PSR12\Sniffs\Functions\ReturnTypeDeclaration",
        r##"<?php
function a() /* c */ : int {}
function b(): /* c */ ?int {}
function &c() // c
: /* d */ A|B {}
$x = function () use ($a) /* c */ : int {};
$x = function () use ($a): /* c */ int {};
$y = fn($a) /* c */ : /* d */ int => 1;
$y = fn(): (A&B)|null => 1;
interface I { function m() /* x */ : static; }
abstract class Z { abstract function fn() /* c */ : self; }
"##,
        &[
            (
                2,
                "SpaceBeforeColon",
                "There must not be a space before the colon in a return type declaration",
            ),
            (
                3,
                "SpaceBeforeReturnType",
                "There must be a single space between the colon and type in a return type declaration",
            ),
            (
                5,
                "SpaceBeforeColon",
                "There must not be a space before the colon in a return type declaration",
            ),
            (
                5,
                "SpaceBeforeReturnType",
                "There must be a single space between the colon and type in a return type declaration",
            ),
            (
                6,
                "SpaceBeforeColon",
                "There must not be a space before the colon in a return type declaration",
            ),
            (
                7,
                "SpaceBeforeReturnType",
                "There must be a single space between the colon and type in a return type declaration",
            ),
            (
                8,
                "SpaceBeforeColon",
                "There must not be a space before the colon in a return type declaration",
            ),
            (
                8,
                "SpaceBeforeReturnType",
                "There must be a single space between the colon and type in a return type declaration",
            ),
            (
                10,
                "SpaceBeforeColon",
                "There must not be a space before the colon in a return type declaration",
            ),
            (
                11,
                "SpaceBeforeColon",
                "There must not be a space before the colon in a return type declaration",
            ),
        ],
    );
}

#[test]
fn trait_imports() {
    assert_errors(
        r"PSR12\Sniffs\Traits\UseDeclaration",
        r##"<?php
class A
{
    public $a;

    use B;
    use C; /* x */ use D;
    const X = 1;
    use E;

    function f() { return new class { public $z; use Q; }; }
}
"##,
        &[
            (
                6,
                "UseAfterBrace",
                "The first trait import statement must be declared on the first non-comment line after the class opening brace",
            ),
            (
                7,
                "SpacingBeforeImport",
                "Each imported trait must be on its own line",
            ),
            (9, "NotGrouped", "Imported traits must be grouped together"),
        ],
    );
}

#[test]
fn trait_rules() {
    assert_errors(
        r"PSR12\Sniffs\Traits\UseDeclaration",
        r##"<?php
class A
{
    use B, C // c
 {
        // first

        B::x insteadof /* c */ C;
        C::x as /* c */ y; /* d */ B::z as private; // e
        B::q /* c */ as  /* d */ r;
        B::q  /* c */  insteadof  /* d */ C;

        // last

    }
    use D {
 x as  // n
        y;
 }
}
enum E
{
    case A;
    use T;
}
$x = new class {
    /** a */
    use B;

    // c
    use D;
};
trait T { /* c */ use B; }
"##,
        &[
            (
                5,
                "OpenBraceNewLine",
                "The opening brace of a trait import statement must be on the same line as the USE keyword",
            ),
            (
                5,
                "SpaceAfterOpeningBrace",
                "First trait conflict resolution statement must be on the line after the opening brace",
            ),
            (
                9,
                "ConflictSameLine",
                "Each trait conflict resolution statement must be on a line by itself",
            ),
            (
                10,
                "SpaceAfterAs",
                "Expected 1 space after AS in trait import statement; 2 found",
            ),
            (
                11,
                "SpaceAfterInsteadof",
                "Expected 1 space after INSTEADOF in trait import statement; 2 found",
            ),
            (
                11,
                "SpaceBeforeInsteadof",
                "Expected 1 space before INSTEADOF in trait import statement; 2 found",
            ),
            (
                15,
                "SpaceBeforeClosingBrace",
                "Closing brace must be on the line after the last trait conflict resolution statement",
            ),
            (
                17,
                "SpaceAfterAs",
                "Expected 1 space after AS in trait import statement; 2 found",
            ),
            (
                24,
                "UseAfterBrace",
                "The first trait import statement must be declared on the first non-comment line after the enum opening brace",
            ),
        ],
    );
}

#[test]
fn class_declaration() {
    assert_errors(
        r"PSR2\Sniffs\Classes\ClassDeclaration",
        r##"<?php
final /* c */ class A
{
} /* x */ $a = 1;
abstract
// c
class B
{
}; echo 1;
final/* c */class C
{
}
$x = new /* c */ class {};
$y = new readonly /* c */ class {};
interface I
{ // phpcs:ignore Foo
}
trait T
{
 // phpcs:disable Foo
}
enum E
{
} ?>
<?php
final readonly /* c */ class Q
{ # phpcs:ignore Foo.Bar -- x
} /** x */
ABSTRACT  /* c */  CLASS R
{
} // x
"##,
        &[
            (
                4,
                "CloseBraceSameLine",
                "Closing class brace must be on a line by itself",
            ),
            (
                7,
                "NewlineBeforeKeyword",
                "Expected 1 space between abstract and class keywords; newline found",
            ),
            (
                9,
                "CloseBraceSameLine",
                "Closing class brace must be on a line by itself",
            ),
            (
                10,
                "SpaceBeforeKeyword",
                "Expected 1 space between final and class keywords; 0 found",
            ),
            (
                16,
                "OpenBraceNotAlone",
                "Opening interface brace must be on a line by itself",
            ),
            (
                24,
                "CloseBraceSameLine",
                "Closing enum brace must be on a line by itself",
            ),
            (
                27,
                "OpenBraceNotAlone",
                "Opening class brace must be on a line by itself",
            ),
            (
                28,
                "CloseBraceSameLine",
                "Closing class brace must be on a line by itself",
            ),
            (
                29,
                "SpaceBeforeKeyword",
                "Expected 1 space between abstract and class keywords; 2 found",
            ),
        ],
    );
}

#[test]
fn pear_class_declaration() {
    assert_errors(
        r"PEAR\Sniffs\Classes\ClassDeclaration",
        r##"<?php
final /* c */ class A
{
} /* x */ $a = 1;
abstract
// c
class B
{
}; echo 1;
final/* c */class C
{
}
$x = new /* c */ class {};
$y = new readonly /* c */ class {};
interface I
{ // phpcs:ignore Foo
}
trait T
{
 // phpcs:disable Foo
}
enum E
{
} ?>
<?php
final readonly /* c */ class Q
{ # phpcs:ignore Foo.Bar -- x
} /** x */
ABSTRACT  /* c */  CLASS R
{
} // x
"##,
        &[
            (
                16,
                "OpenBraceNotAlone",
                "Opening interface brace must be on a line by itself",
            ),
            (
                27,
                "OpenBraceNotAlone",
                "Opening class brace must be on a line by itself",
            ),
        ],
    );
}

#[test]
fn property_declaration() {
    assert_errors(
        r"PSR2\Sniffs\Classes\PropertyDeclaration",
        r##"<?php
class A
{
    var $a, $_b;
    static $c;
    var string /* c */ $d;
    public string  /* c */ $e;
    public ?string
    // c
    $f;
    private(set) int $g;
    protected private(set) $_;
    #[Foo(1)] readonly int $h;
    public $x = [self::$y, 1], $z = 2;
    public $__k;
    public int $hook { get => $this->hook; set ($v) { $_t = $v; $this->x = $v; if ($v) { $w = 1; } } }
    function __construct(private $p, $_q, protected readonly int  /* c */ $r) { static $s; $f = function ($_x) use ($_y) { $_z = 1; }; }
    public A|B|null  /* c */ $u;
    public (A&B)|null  /* c */ $v;
    final $w; abstract $ww;
}
interface I { public string $a { get; } string $b { get; } }
trait T { var $_a; }
enum E { const A = 1; function a() { $_a = 1; } }
$o = new class { var $_a; public function x() { $_b = "$_c"; } };
$_g = 1;
"##,
        &[
            (
                4,
                "Multiple",
                "There must not be more than one property declared per statement",
            ),
            (
                4,
                "ScopeMissing",
                "Visibility must be declared on property \"$a\"",
            ),
            (
                4,
                "Underscore",
                "Property name \"$_b\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                4,
                "VarUsed",
                "The var keyword must not be used to declare a property",
            ),
            (
                5,
                "ScopeMissing",
                "Visibility must be declared on property \"$c\"",
            ),
            (
                6,
                "ScopeMissing",
                "Visibility must be declared on property \"$d\"",
            ),
            (
                6,
                "VarUsed",
                "The var keyword must not be used to declare a property",
            ),
            (
                7,
                "SpacingAfterType",
                "There must be 1 space after the property type declaration; 2 found",
            ),
            (
                8,
                "SpacingAfterType",
                "There must be 1 space after the property type declaration; newline found",
            ),
            (
                12,
                "Underscore",
                "Property name \"$_\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                13,
                "ScopeMissing",
                "Visibility must be declared on property \"$h\"",
            ),
            (
                14,
                "Multiple",
                "There must not be more than one property declared per statement",
            ),
            (
                15,
                "Underscore",
                "Property name \"$__k\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                16,
                "Multiple",
                "There must not be more than one property declared per statement",
            ),
            (
                16,
                "Multiple",
                "There must not be more than one property declared per statement",
            ),
            (
                16,
                "Multiple",
                "There must not be more than one property declared per statement",
            ),
            (
                16,
                "Multiple",
                "There must not be more than one property declared per statement",
            ),
            (
                16,
                "Multiple",
                "There must not be more than one property declared per statement",
            ),
            (
                16,
                "ScopeMissing",
                "Visibility must be declared on property \"$_t\"",
            ),
            (
                16,
                "ScopeMissing",
                "Visibility must be declared on property \"$this\"",
            ),
            (
                16,
                "ScopeMissing",
                "Visibility must be declared on property \"$this\"",
            ),
            (
                16,
                "ScopeMissing",
                "Visibility must be declared on property \"$v\"",
            ),
            (
                16,
                "ScopeMissing",
                "Visibility must be declared on property \"$v\"",
            ),
            (
                16,
                "Underscore",
                "Property name \"$_t\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                18,
                "SpacingAfterType",
                "There must be 1 space after the property type declaration; 2 found",
            ),
            (
                19,
                "SpacingAfterType",
                "There must be 1 space after the property type declaration; 2 found",
            ),
            (
                20,
                "ScopeMissing",
                "Visibility must be declared on property \"$w\"",
            ),
            (
                20,
                "ScopeMissing",
                "Visibility must be declared on property \"$ww\"",
            ),
            (
                22,
                "ScopeMissing",
                "Visibility must be declared on property \"$b\"",
            ),
            (
                23,
                "ScopeMissing",
                "Visibility must be declared on property \"$_a\"",
            ),
            (
                23,
                "Underscore",
                "Property name \"$_a\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                23,
                "VarUsed",
                "The var keyword must not be used to declare a property",
            ),
            (
                25,
                "ScopeMissing",
                "Visibility must be declared on property \"$_a\"",
            ),
            (
                25,
                "Underscore",
                "Property name \"$_a\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                25,
                "VarUsed",
                "The var keyword must not be used to declare a property",
            ),
        ],
    );
}

#[test]
fn method_declaration() {
    assert_errors(
        r"PSR2\Sniffs\Methods\MethodDeclaration",
        r##"<?php
class A { function _a() {} function __b() {} function _() {} function &_c() {} function _1() { function _d() {} return new class { function _e() {} }; } }
function _f() {}
interface I { function _g(); }
enum E { function _h() {} }
trait T { function _i() { return function () {}; } }
class B { function _list() {} function __() {} function _É() {} }
"##,
        &[
            (
                2,
                "Underscore",
                "Method name \"_1\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                2,
                "Underscore",
                "Method name \"_a\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                2,
                "Underscore",
                "Method name \"_c\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                2,
                "Underscore",
                "Method name \"_e\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                4,
                "Underscore",
                "Method name \"_g\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                5,
                "Underscore",
                "Method name \"_h\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                6,
                "Underscore",
                "Method name \"_i\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                7,
                "Underscore",
                "Method name \"_list\" should not be prefixed with an underscore to indicate visibility",
            ),
            (
                7,
                "Underscore",
                "Method name \"_É\" should not be prefixed with an underscore to indicate visibility",
            ),
        ],
    );
}

#[test]
fn use_before_namespace() {
    assert_errors(
        r"PSR2\Sniffs\Namespaces\UseDeclaration",
        r##"<?php
use A\B;
use A\C;
use D;
use E;
namespace X;
use F;

$a = function () use ($b) {};
class Q { use T, U; }
"##,
        &[
            (
                2,
                "UseBeforeNamespace",
                "USE declarations must go after the namespace declaration",
            ),
            (
                3,
                "UseBeforeNamespace",
                "USE declarations must go after the namespace declaration",
            ),
            (
                4,
                "UseBeforeNamespace",
                "USE declarations must go after the namespace declaration",
            ),
            (
                5,
                "UseBeforeNamespace",
                "USE declarations must go after the namespace declaration",
            ),
        ],
    );
}

#[test]
fn switch_declaration() {
    assert_errors(
        r"PSR2\Sniffs\ControlStructures\SwitchDeclaration",
        r##"<?php
switch ($a) {
    case 1:
        if ($b) { return 1; } else if ($c) { return 2; } else { return 3; }
    case 2:
        if ($b) { return 1; } elseif ($c) { return 2; } else { return 3; }
    case 3:
        if ($b) { return 1; } elseif ($c) { foo(); } else { return 3; }
    case 4:
        try { return 1; } catch (A $e) { foo(); } finally { return 2; }
    case 5:
        try { return 1; } catch (A $e) { foo(); } finally { bar(); }
    case 6:
        try { return 1; } catch (A $e) { throw $e; } catch (B) { exit; }
    case 7:
        switch ($b) { case 1:
                          return 1; case 2: 
                foo();
                                        break; default:
                                                   return 3; }
    case 8:
        switch ($b) { case 1:
                          return 1; default:
                                        return 3; }
    case 9:
        switch ($b) { case 1: 
                case 2: 
                default: 
                }
    case 10:
        switch ($b) { case 1:
                          return 1; }
    case 11:
        foreach ($a as $b) { return 1; }
    case 13:
        goto end;
    case 14:
        foo();
        /** doc */
    case 15:
        foo(); // x
        // no break
    case 16:
        foo(); // x
    case 17:
        $x = match ($a) { 1 => 2, default => 3 };
    case 18:
        return match ($a) { 1 => 2, default => 3 };
    case 19:
        $f = function () { return 1; };
    case 20: 
        ?>html<?php
    case 22:
        while (true) { return 1; }
    case 23:
    case 24: {
        foo();
    }
    case 25: {
        foo();
        break;
    }
    // c
    case 26:
        foo();
        phpinfo();
        // phpcs:ignore
    default: { foo(); }
    case 28:
        
        
        
        
        \exit(1);
    case 29:
        die('x');
    case 30:
        continue 2;
    case 31:
        foo();
    default:
        foo();
}
switch ($a): case 1: 
        foo(); case 2: 
        bar(); endswitch;
switch ($a) { }
switch ($a) { default: 
        foo(); case 1: 
        bar(); }

switch ($a) {
    case 1:
        if ($b) :
            return 1;
        else :
            return 2;
        endif;
    case 2:
        {
            foo();
        }
    case 3:
        
        
        
        
        foo();
        ?>x<?php
    case 4:
        
        
        
        
        foo();
}
"##,
        &[
            (
                7,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                11,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                15,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                25,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                30,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                33,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                45,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                49,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                51,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                53,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                56,
                "WrongOpener",
                "CASE statements must not use a braced block after the colon",
            ),
            (
                59,
                "WrongOpener",
                "CASE statements must not use a braced block after the colon",
            ),
            (
                68,
                "WrongOpener",
                "DEFAULT statements must not use a braced block after the colon",
            ),
            (
                79,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                84,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                93,
                "TerminatingComment",
                "There must be a comment when fall-through is intentional in a non-empty case body",
            ),
            (
                99,
                "WrongOpener",
                "CASE statements must not use a braced block after the colon",
            ),
        ],
    );
}

#[test]
fn statements_on_a_line() {
    assert_errors(
        r"Generic\Sniffs\Formatting\DisallowMultipleStatements",
        r##"<?php
$a = 1; /* phpcs:ignore Foo */ $b = 2;
$a = 1;
/* phpcs:disable Foo */ $b = 2; // phpcs:ignore Foo
$c = 1;
$d = 2; # phpcs:ignore X
for ($i = 0; /* phpcs:ignore X */ $i < 1; $i++) { $a = 1; /* @phpcs:ignore Y */ $b = 1;
$c = 2; }
"##,
        &[
            (
                2,
                "SameLine",
                "Each PHP statement must be on a line by itself",
            ),
            (
                7,
                "SameLine",
                "Each PHP statement must be on a line by itself",
            ),
        ],
    );
}

#[test]
fn space_after_cast() {
    assert_errors(
        r"Generic\Sniffs\Formatting\SpaceAfterCast",
        r##"<?php
$a = (int) /* c */ $b;
$a = (int)// c
$b;
$a = (string)  /** d */  $b;
$a = (int) $b; $c = ( float ) /* x */ 1;
$a = (binary) /* c */ $b; $a = (object) # x
  [];
"##,
        &[
            (
                2,
                "CommentFound",
                "Expected 1 space after cast statement; comment found",
            ),
            (
                3,
                "CommentFound",
                "Expected 1 space after cast statement; comment found",
            ),
            (
                5,
                "CommentFound",
                "Expected 1 space after cast statement; comment found",
            ),
            (
                6,
                "CommentFound",
                "Expected 1 space after cast statement; comment found",
            ),
            (
                7,
                "CommentFound",
                "Expected 1 space after cast statement; comment found",
            ),
            (
                7,
                "CommentFound",
                "Expected 1 space after cast statement; comment found",
            ),
        ],
    );
}

#[test]
fn space_after_not() {
    assert_errors(
        r"Generic\Sniffs\Formatting\SpaceAfterNot",
        r##"<?php
$a = ! /* c */ $b;
$a = !/* c */$b;
$a = ! // c
$b;
$a = ! !/* x */ $b;
"##,
        &[
            (
                2,
                "CommentFound",
                "Expected 1 space after NOT operator; comment found",
            ),
            (
                3,
                "CommentFound",
                "Expected 1 space after NOT operator; comment found",
            ),
            (
                4,
                "CommentFound",
                "Expected 1 space after NOT operator; comment found",
            ),
            (
                6,
                "CommentFound",
                "Expected 1 space after NOT operator; comment found",
            ),
        ],
    );
}

#[test]
fn space_after_spread() {
    assert_errors(
        r"Generic\Sniffs\WhiteSpace\SpreadOperatorSpacingAfter",
        r##"<?php
foo(... /* c */ $a);
foo(.../* c */$a, ... // x
$b);
foo(... /* c */);
function a(int ... /* d */ $x) {}
$a = [... /* x */ [1]];
"##,
        &[
            (
                2,
                "CommentFound",
                "Expected 0 spaces after the spread operator; comment found",
            ),
            (
                3,
                "CommentFound",
                "Expected 0 spaces after the spread operator; comment found",
            ),
            (
                3,
                "CommentFound",
                "Expected 0 spaces after the spread operator; comment found",
            ),
            (
                6,
                "CommentFound",
                "Expected 0 spaces after the spread operator; comment found",
            ),
            (
                7,
                "CommentFound",
                "Expected 0 spaces after the spread operator; comment found",
            ),
        ],
    );
}

#[test]
fn goto_label() {
    assert_errors(
        r"Generic\Sniffs\WhiteSpace\GotoTargetSpacing",
        r##"<?php
end /* c */ :
foo();
$a = $b ? C /* c */ : D;
switch ($a) { case FOO /* c */ : break; }
{ end2 // c
: bar(); }
foo(a /* c */ : 1);
enum E /* c */ : int { case A = 1; }
A::B /* c */ ?: 1;
"##,
        &[
            (
                2,
                "CommentFound",
                "There should be no space between goto label \"end\" and the colon following it. Found: comment",
            ),
            (
                6,
                "CommentFound",
                "There should be no space between goto label \"end2\" and the colon following it. Found: comment",
            ),
        ],
    );
}

#[test]
fn increment() {
    assert_errors(
        r"Generic\Sniffs\WhiteSpace\IncrementDecrementSpacing",
        r##"<?php
$a /* c */ ++;
++ /* c */ $a;
-- // c
$a;
$a[1] /* c */ --;
$a->b /* c */ ++;
++ /* c */ $a->b;
++ /* c */ \Foo\B::$a;
$a = $b++ /* c */ + 1;
$a = $b /* c */ ++ /* d */ + $c;
${'a'} /* c */ ++;
for (;; $i /* c */ ++) {}
"##,
        &[
            (
                2,
                "SpaceAfterIncrement",
                "Expected no spaces between $a and the increment operator; comment found",
            ),
            (
                3,
                "SpaceAfterIncrement",
                "Expected no spaces between the increment operator and $a; comment found",
            ),
            (
                4,
                "SpaceAfterDecrement",
                "Expected no spaces between the decrement operator and $a; comment found",
            ),
            (
                6,
                "SpaceAfterDecrement",
                "Expected no spaces between ] and the decrement operator; comment found",
            ),
            (
                7,
                "SpaceAfterIncrement",
                "Expected no spaces between b and the increment operator; comment found",
            ),
            (
                8,
                "SpaceAfterIncrement",
                "Expected no spaces between the increment operator and $a; comment found",
            ),
            (
                9,
                "SpaceAfterIncrement",
                "Expected no spaces between the increment operator and \\Foo\\B; comment found",
            ),
            (
                11,
                "SpaceAfterIncrement",
                "Expected no spaces between $b and the increment operator; comment found",
            ),
            (
                13,
                "SpaceAfterIncrement",
                "Expected no spaces between $i and the increment operator; comment found",
            ),
        ],
    );
}

#[test]
fn yield_from() {
    assert_errors(
        r"Generic\Sniffs\WhiteSpace\LanguageConstructSpacing",
        r##"<?php
function a() {
    yield /* c */ from b();
    yield	// c
    from b();
    yield from b();
    yield /* a
    b */ from b();
    YIELD /** d */ FROM b();
    yield $from;
    $x = yield /* c */ $a;
}
"##,
        &[
            (
                3,
                "IncorrectYieldFromWithComment",
                "Language constructs must be followed by a single space; expected 1 space between YIELD FROM found \"yield /* c */ from\"",
            ),
            (
                4,
                "IncorrectYieldFromWithComment",
                "Language constructs must be followed by a single space; expected 1 space between YIELD FROM found \"yield   // c\x1b[30;1m\\n\x1b[0m    from\"",
            ),
            (
                7,
                "IncorrectYieldFromWithComment",
                "Language constructs must be followed by a single space; expected 1 space between YIELD FROM found \"yield /* a\x1b[30;1m\\n\x1b[0m    b */ from\"",
            ),
            (
                9,
                "IncorrectYieldFromWithComment",
                "Language constructs must be followed by a single space; expected 1 space between YIELD FROM found \"YIELD /** d */ FROM\"",
            ),
        ],
    );
}

#[test]
fn space_indent() {
    assert_errors(
        r"Generic\Sniffs\WhiteSpace\DisallowSpaceIndent",
        r##"<?php
$a = <<<EOT
  a
  EOT;
$a = <<<'EOT'
    a
    EOT;
$a = <<<EOT
	a
	EOT;
$a = <<<E
   a
   E;
$a = [<<<E
 	 a
 	 E, <<<LONGER
 	a
 	LONGER, <<<X
a
X];
$a = <<<E
	  a
	  E;
$b = <<<EOTT
    a
    EOTT;
"##,
        &[
            (
                4,
                "SpacesUsedHeredocCloser",
                "Tabs must be used to indent lines; spaces are not allowed",
            ),
            (
                7,
                "SpacesUsedHeredocCloser",
                "Tabs must be used to indent lines; spaces are not allowed",
            ),
            (
                13,
                "SpacesUsedHeredocCloser",
                "Tabs must be used to indent lines; spaces are not allowed",
            ),
            (
                16,
                "SpacesUsedHeredocCloser",
                "Tabs must be used to indent lines; spaces are not allowed",
            ),
            (
                18,
                "SpacesUsedHeredocCloser",
                "Tabs must be used to indent lines; spaces are not allowed",
            ),
            (
                23,
                "SpacesUsedHeredocCloser",
                "Tabs must be used to indent lines; spaces are not allowed",
            ),
            (
                26,
                "SpacesUsedHeredocCloser",
                "Tabs must be used to indent lines; spaces are not allowed",
            ),
        ],
    );
}

#[test]
fn tab_indent() {
    assert_errors(
        r"Generic\Sniffs\WhiteSpace\DisallowTabIndent",
        r##"<?php
$a = <<<EOT
  a
  EOT;
$a = <<<'EOT'
    a
    EOT;
$a = <<<EOT
	a
	EOT;
$a = <<<E
   a
   E;
$a = [<<<E
 	 a
 	 E, <<<LONGER
 	a
 	LONGER, <<<X
a
X];
$a = <<<E
	  a
	  E;
$b = <<<EOTT
    a
    EOTT;
"##,
        &[
            (
                10,
                "TabsUsedHeredocCloser",
                "Spaces must be used to indent lines; tabs are not allowed",
            ),
            (
                16,
                "TabsUsedHeredocCloser",
                "Spaces must be used to indent lines; tabs are not allowed",
            ),
            (
                18,
                "TabsUsedHeredocCloser",
                "Spaces must be used to indent lines; tabs are not allowed",
            ),
            (
                23,
                "TabsUsedHeredocCloser",
                "Spaces must be used to indent lines; tabs are not allowed",
            ),
        ],
    );
}

#[test]
fn function_brace() {
    assert_errors(
        r"Generic\Sniffs\Functions\OpeningFunctionBraceBsdAllman",
        r##"<?php
function a() // c
// d
{
}

function b()
/* c */

{
}

class A
{
    function g(
        $a
    ): int
    // d
    {
    }
}
"##,
        &[
            (
                4,
                "BraceSpacing",
                "Opening brace should be on the line after the declaration; found 1 blank line(s)",
            ),
            (
                10,
                "BraceSpacing",
                "Opening brace should be on the line after the declaration; found 2 blank line(s)",
            ),
            (
                19,
                "BraceSpacing",
                "Opening brace should be on the line after the declaration; found 1 blank line(s)",
            ),
        ],
    );
}

#[test]
fn pear_function_declaration() {
    assert_errors(
        r"PEAR\Sniffs\Functions\FunctionDeclaration",
        r##"<?php
function a() // c
// d
{
}
function b()
/* c */

{
}
function c(): int /* x
{
}
class A {
    function d() /* c */
    {
    }

    abstract function e();

    function f(
        $a
    ) { /* c */
    /* d */ 
    }

    function g(
        $a
    ): int {
    // d
    }
}
$x = function () {
 // c

};
$x = function () use (
    $a
) { // c
/* x */ 
};
$x = function () use (
    $a
) : 
 int {
};
"##,
        &[
            (
                4,
                "BraceSpacing",
                "Opening brace should be on the line after the declaration; found 1 blank line(s)",
            ),
            (
                9,
                "BraceSpacing",
                "Opening brace should be on the line after the declaration; found 2 blank line(s)",
            ),
            (
                16,
                "BraceSpacing",
                "Opening brace should be on the line after the declaration; found 4 blank line(s)",
            ),
            (
                45,
                "NewlineBeforeOpenBrace",
                "The closing parenthesis and the opening brace of a multi-line function declaration must be on the same line",
            ),
        ],
    );
}

#[test]
fn multi_line_condition() {
    assert_errors(
        r"PEAR\Sniffs\ControlStructures\MultiLineCondition",
        r##"<?php
if ($a
    && $b // c
    + $c
) {
}
if ($a // c
    $b
) {
}
if (foo(1,
    2) /* c */
    === 1
    /* x */ && $b
    // y
    || $c
    /* c */
    && $d
) {
}
if ($a === /* c */
    $b
    && ($c // x
    . $d)
    xor $e
) {
} elseif ($a
    /** d */
    + $c
    && [1, // c
    2]
) {
}
"##,
        &[
            (
                4,
                "StartWithBoolean",
                "Each line in a multi-line IF statement must begin with a boolean operator",
            ),
            (
                8,
                "StartWithBoolean",
                "Each line in a multi-line IF statement must begin with a boolean operator",
            ),
            (
                13,
                "StartWithBoolean",
                "Each line in a multi-line IF statement must begin with a boolean operator",
            ),
            (
                22,
                "StartWithBoolean",
                "Each line in a multi-line IF statement must begin with a boolean operator",
            ),
            (
                24,
                "StartWithBoolean",
                "Each line in a multi-line IF statement must begin with a boolean operator",
            ),
            (
                29,
                "StartWithBoolean",
                "Each line in a multi-line IF statement must begin with a boolean operator",
            ),
            (
                31,
                "StartWithBoolean",
                "Each line in a multi-line IF statement must begin with a boolean operator",
            ),
        ],
    );
}

#[test]
fn array_declaration() {
    assert_errors(
        r"Squiz\Sniffs\Arrays\ArrayDeclaration",
        r##"<?php
$a = array /* c */ (
      1,
      2,
     );
$a = array // c
(
    1,
    'b' => 2,
     );
$a = [
    'a' => 1,
    2,
    3,
     ];
$a = [
    'a' => 1,
    ...$b,
    3,
     ];
$a = [
      1 /* x */ ,
      2
    // y
    ,
      3, /* z */
     ];
$a = [
    // only
    1,
     ];
$a = [
    // nothing
     ];
foreach ($a as [
    1,
    'b' => $c
]) {}
$a = [
    [
     1,
     2,
    ],
      'a' => fn () => 1,
     ];
$a = [
      <<<E
    a
    E
,
      2,
     ];
"##,
        &[
            (
                2,
                "SpaceAfterKeyword",
                "There must be no space between the \"array\" keyword and the opening parenthesis",
            ),
            (
                6,
                "SpaceAfterKeyword",
                "There must be no space between the \"array\" keyword and the opening parenthesis",
            ),
            (
                9,
                "KeySpecified",
                "Key specified for array entry; first entry has no key",
            ),
            (
                13,
                "NoKeySpecified",
                "No key specified for array entry; first entry specifies key",
            ),
            (
                19,
                "NoKeySpecified",
                "No key specified for array entry; first entry specifies key",
            ),
            (
                22,
                "SpaceBeforeComma",
                "Expected 0 spaces before comma; 1 found",
            ),
            (
                25,
                "SpaceBeforeComma",
                "Expected 0 spaces before comma; 4 found",
            ),
            (
                28,
                "MultiLineNotAllowed",
                "Multi-line array contains a single value; use single-line array instead",
            ),
            (
                32,
                "MultiLineNotAllowed",
                "Multi-line array contains a single value; use single-line array instead",
            ),
        ],
    );
}

#[test]
fn squiz_class_declaration() {
    assert_errors(
        r"Squiz\Sniffs\Classes\ClassDeclaration",
        r##"<?php
class A
{
    
}

interface B
{
}

trait C
{
}

$x = new class {};
$y = B::class;
"##,
        &[
            (
                5,
                "NewLineBeforeCloseBrace",
                "Expected 0 spaces before closing brace; newline found",
            ),
            (
                7,
                "MultipleClasses",
                "Only one interface or class is allowed in a file",
            ),
        ],
    );
}

#[test]
fn squiz_class_modifier() {
    assert_errors(
        r"Squiz\Sniffs\Classes\ClassDeclaration",
        r##"<?php
final /* c */class A
{
    public $a;
  
} // x

enum E
{
}

abstract
// c
class B
{
}
"##,
        &[
            (
                2,
                "SpaceBeforeKeyword",
                "Expected 1 space between final and class keywords; 0 found",
            ),
            (
                6,
                "NewLineBeforeCloseBrace",
                "Expected 0 spaces before closing brace; newline found",
            ),
            (
                14,
                "MultipleClasses",
                "Only one interface or class is allowed in a file",
            ),
            (
                14,
                "MultipleClasses",
                "Only one interface or class is allowed in a file",
            ),
            (
                14,
                "NewlineBeforeKeyword",
                "Expected 1 space between abstract and class keywords; newline found",
            ),
        ],
    );
}

#[test]
fn control_signature() {
    assert_errors(
        r"Squiz\Sniffs\ControlStructures\ControlSignature",
        r##"<?php
if ($a) {
    a();
} // c
else {
    b();
}
if ($a) {
    a();
} /* c */ elseif ($b) {
    b();
}/* d */else {
    c();
}
do {
    a();
} /** e */
while ($a);
try {
    a();
}  # f
catch (E $e) {
    b();
}   /* g */ finally {
    c();
}
if ($a) :
    a();
// x
else :
    b();
endif;
"##,
        &[
            (
                4,
                "SpaceAfterCloseBrace",
                "Expected 1 space after closing brace; newline found",
            ),
            (
                12,
                "SpaceAfterCloseBrace",
                "Expected 1 space after closing brace; 0 found",
            ),
            (
                17,
                "SpaceAfterCloseBrace",
                "Expected 1 space after closing brace; newline found",
            ),
            (
                21,
                "SpaceAfterCloseBrace",
                "Expected 1 space after closing brace; newline found",
            ),
            (
                24,
                "SpaceAfterCloseBrace",
                "Expected 1 space after closing brace; 3 found",
            ),
        ],
    );
}

#[test]
fn for_loop() {
    assert_errors(
        r"Squiz\Sniffs\ControlStructures\ForLoopDeclaration",
        r##"<?php
for ($i = 0; $i < 1; $i++ // c
) {
}
for ($i = 0; $i < 1; $i++ /* c */) {
}
for ($i = 0; $i < 1; $i++ /* a
    b */
) {
}
for (;; // c
) {
}
"##,
        &[(
            9,
            "SpacingBeforeClose",
            "Whitespace found before closing bracket of FOR loop",
        )],
    );
}

#[test]
fn squiz_switch_declaration() {
    assert_errors(
        r"Squiz\Sniffs\ControlStructures\SwitchDeclaration",
        r##"<?php
switch ($a) {
    case 1:

        a();

    break;

    case 2:
    case 3:
    break;

    case 4:
        // c
    break;

    default:
        // c
        b();
    break;

}
switch ($a) {
}
switch ($a) {
    default:
    break;
}
if ($x) {
    switch ($a) {
        case 1:
        return 1;

        case 2:
            switch ($b) {
                case 1:
                break;
            }
        break;

        default:
            a();
            // c

        return 2;

            // d
  }
}
switch ($a):
    case 1:
        a();
    exit;

    default:
        a();
endswitch;
function f() {
    switch ($a) {
        case 1:
        default:

        break;
    }
    switch ($a) {
        default:
            // c
        throw new E();
        case FOO:{
            a();
            break;
        }
        case BAR:
            if ($x) {
                break;
            }
    }
}
"##,
        &[
            (
                3,
                "SpacingAfterCase",
                "Blank lines are not allowed after CASE statements",
            ),
            (
                7,
                "SpacingBeforeBreak",
                "Blank lines are not allowed before case breaking statements",
            ),
            (9, "EmptyCase", "Empty CASE statements are not allowed"),
            (10, "EmptyCase", "Empty CASE statements are not allowed"),
            (13, "EmptyCase", "Empty CASE statements are not allowed"),
            (
                20,
                "SpacingAfterDefaultBreak",
                "Blank lines are not allowed after the DEFAULT case's breaking statement",
            ),
            (
                23,
                "MissingCase",
                "SWITCH statements must contain at least one CASE statement",
            ),
            (
                23,
                "MissingDefault",
                "All SWITCH statements must contain a DEFAULT case",
            ),
            (
                25,
                "MissingCase",
                "SWITCH statements must contain at least one CASE statement",
            ),
            (
                26,
                "EmptyDefault",
                "Comment required for empty DEFAULT case",
            ),
            (
                35,
                "MissingDefault",
                "All SWITCH statements must contain a DEFAULT case",
            ),
            (36, "EmptyCase", "Empty CASE statements are not allowed"),
            (
                45,
                "SpacingAfterDefaultBreak",
                "Blank lines are not allowed after the DEFAULT case's breaking statement",
            ),
            (
                45,
                "SpacingBeforeBreak",
                "Blank lines are not allowed before case breaking statements",
            ),
            (
                48,
                "CloseBraceAlign",
                "Closing brace of SWITCH statement must be aligned with SWITCH keyword",
            ),
            (
                55,
                "DefaultNoBreak",
                "DEFAULT case must have a breaking statement",
            ),
            (
                61,
                "EmptyDefault",
                "Comment required for empty DEFAULT case",
            ),
            (
                63,
                "SpacingBeforeBreak",
                "Blank lines are not allowed before case breaking statements",
            ),
        ],
    );
}

#[test]
fn operator_bracket() {
    assert_errors(
        r"Squiz\Sniffs\Formatting\OperatorBracket",
        r##"<?php
$a = - 1;
$a = (1 + - 2);
return - 3;
$a = $b == - 1.5;
$a = +$b;
$a = $b . -$c;
$a = -$c;
foo($a, -$b);
$a = $b ? -$c : -$d;
$a = $b && -$c;
$a = 'a' . (1 - 2);
echo -$a;
$a = [-1, - 2, -$b];
$a = -foo();
if (-$a > 1) {}
$a = $b[-$c];
"##,
        &[
            (
                2,
                "SpacingAfterMinus",
                "No space allowed between minus sign and number",
            ),
            (
                3,
                "SpacingAfterMinus",
                "No space allowed between minus sign and number",
            ),
            (
                5,
                "SpacingAfterMinus",
                "No space allowed between minus sign and number",
            ),
            (6, "MissingBrackets", "Operation must be bracketed"),
            (7, "MissingBrackets", "Operation must be bracketed"),
            (8, "MissingBrackets", "Operation must be bracketed"),
            (10, "MissingBrackets", "Operation must be bracketed"),
            (10, "MissingBrackets", "Operation must be bracketed"),
            (11, "MissingBrackets", "Operation must be bracketed"),
            (13, "MissingBrackets", "Operation must be bracketed"),
            (15, "MissingBrackets", "Operation must be bracketed"),
        ],
    );
}

#[test]
fn argument_spacing() {
    assert_errors(
        r"Squiz\Sniffs\Functions\FunctionDeclarationArgumentSpacing",
        r##"<?php
function a($a /* c */ = /* d */ 1, $b /* c */=2, $c= // x
  3) {}
function b(
    $a // c
    =1,
    $b/* c */=/* d */1
) {}
$x = fn ($a /* c */ =1) => 1;
$x = function ($a= /* c */ 1) use ($b) {};
"##,
        &[
            (
                2,
                "SpaceAfterEquals",
                "Incorrect spacing between default value and equals sign for argument \"$a\"; expected 0 but found 1",
            ),
            (
                2,
                "SpaceAfterEquals",
                "Incorrect spacing between default value and equals sign for argument \"$c\"; expected 0 but found newline",
            ),
            (
                2,
                "SpaceBeforeEquals",
                "Incorrect spacing between argument \"$a\" and equals sign; expected 0 but found 1",
            ),
            (
                2,
                "SpaceBeforeEquals",
                "Incorrect spacing between argument \"$b\" and equals sign; expected 0 but found 1",
            ),
            (
                6,
                "SpaceBeforeEquals",
                "Incorrect spacing between argument \"$a\" and equals sign; expected 0 but found newline",
            ),
            (
                9,
                "SpaceBeforeEquals",
                "Incorrect spacing between argument \"$a\" and equals sign; expected 0 but found 1",
            ),
            (
                10,
                "SpaceAfterEquals",
                "Incorrect spacing between default value and equals sign for argument \"$a\"; expected 0 but found 1",
            ),
        ],
    );
}

#[test]
fn squiz_function_declaration() {
    assert_errors(
        r"Squiz\Sniffs\Functions\MultiLineFunctionDeclaration",
        r##"<?php
function a($a // c
)
{
}
function b($a, $b /* c */
)
{
}
function c(
    $a
) { // c
}
function d(
    $a
) {
/* c */ 
}
$x = function ($a // c
) {
};
$x = function () use ($a // c
) {
};
function e()
// c
{
}
class A { function f($a /* c
 */)
{} }
"##,
        &[
            (
                3,
                "CloseBracketNewLine",
                "There must not be a newline before the closing parenthesis of a single-line function declaration",
            ),
            (
                7,
                "CloseBracketNewLine",
                "There must not be a newline before the closing parenthesis of a single-line function declaration",
            ),
            (
                20,
                "CloseBracketNewLine",
                "There must not be a newline before the closing parenthesis of a single-line function declaration",
            ),
            (
                27,
                "BraceSpacing",
                "Opening brace should be on the line after the declaration; found 1 blank line(s)",
            ),
        ],
    );
}

#[test]
fn embedded_php() {
    assert_errors(
        r"Squiz\Sniffs\PHP\EmbeddedPhp",
        r##"<p><?php foo(); bar(); ?></p>
<?php a(); b(); c(); // x ?>
<?= $a; $b; ?>
<?php for ($i = 0; $i < 1; $i++) { ?>
<?php } ?>
<?php a(); b(); ?>
<?php $a = function () { a(); b(); }; ?>
<?php a(); ; ?>
"##,
        &[
            (
                1,
                "MultipleStatements",
                "Inline PHP statement must contain a single statement; 2 found",
            ),
            (
                2,
                "MultipleStatements",
                "Inline PHP statement must contain a single statement; 3 found",
            ),
            (
                3,
                "MultipleStatements",
                "Inline PHP statement must contain a single statement; 2 found",
            ),
            (
                6,
                "MultipleStatements",
                "Inline PHP statement must contain a single statement; 2 found",
            ),
            (
                7,
                "MultipleStatements",
                "Inline PHP statement must contain a single statement; 3 found",
            ),
            (
                8,
                "MultipleStatements",
                "Inline PHP statement must contain a single statement; 2 found",
            ),
        ],
    );
}

#[test]
fn operator_spacing() {
    assert_errors(
        r"Squiz\Sniffs\WhiteSpace\OperatorSpacing",
        r##"<?php
$a = // c
    1;
$a = $b // c
    + $c;
$a = $b /* c */  + $c;
$a = $b + /* c */ $c;
$a = $b + // c
    $c;
$a // x
    = 1;
$a = $b & // c
    $c;
$a = $b
    /** d */
    ? 1 // x
    : 2;
$a = ['a' // c
    => 1, 'b' => // d
    2];
if ($a // c
    && $b // d
    === $c) {}
$a = $b // c
    ?: 1;
$a = $b # c
    ?? 1;
declare(strict_types = /* c */ 1);
$a /* c */

    += 1;
$a = $b // c
    instanceof C;
"##,
        &[
            (
                5,
                "SpacingBefore",
                "Expected 1 space before \"+\"; newline found",
            ),
            (6, "SpacingBefore", "Expected 1 space before \"+\"; 2 found"),
            (
                16,
                "SpacingBefore",
                "Expected 1 space before \"?\"; newline found",
            ),
            (
                17,
                "SpacingBefore",
                "Expected 1 space before \":\"; newline found",
            ),
            (
                23,
                "SpacingBefore",
                "Expected 1 space before \"===\"; newline found",
            ),
            (
                25,
                "SpacingBefore",
                "Expected 1 space before \"?\"; newline found",
            ),
            (
                27,
                "SpacingBefore",
                "Expected 1 space before \"??\"; newline found",
            ),
            (
                33,
                "SpacingBefore",
                "Expected 1 space before \"instanceof\"; newline found",
            ),
        ],
    );
}

#[test]
fn anonymous_class() {
    assert_errors(
        r"PSR12\Sniffs\Classes\AnonClassDeclaration",
        r##"<?php
$a = new readonly
// c
class {
};
$a = new readonly /* c */ class {
};
$a = new readonly  /* c */ class extends B {
};
foo(new class {
}, 1);
"##,
        &[(
            4,
            "NewlineBeforeKeyword",
            "Expected 1 space between readonly and class keywords; newline found",
        )],
    );
}

/// PHP_CodeSniffer changes what this does: "!($b + $c)".
#[test]
fn operation_that_brackets_would_break() {
    assert_errors(
        r"Squiz\Sniffs\Formatting\OperatorBracket",
        "<?php\n$a = !$b + $c;\n",
        &[(2, "MissingBrackets", "Operation must be bracketed")],
    );
}
