//! Rule options; the expected code comes from blink.

use ecs_rust::ecs_config::read;
use ecs_rust::stream::Stream;
use std::path::PathBuf;

fn fix(class: &str, config: &str, code: &str) -> String {
    fix_file(class, config, code, None)
}

fn fix_file(class: &str, config: &str, code: &str, path: Option<&str>) -> String {
    let json = format!(
        r#"{{"rules": [{{"class": {}, "config": {config}}}]}}"#,
        json_string(class)
    );
    let config = read(&json).unwrap();
    assert!(config.config_ignored.is_empty());
    let mut s = Stream::from_source(code.as_bytes());
    s.path = path.map(PathBuf::from);
    for fixer in &config.fixers {
        let _ = fixer.is_candidate(&s) && fixer.fix(&mut s);
    }
    String::from_utf8(s.render()).unwrap()
}

fn json_string(v: &str) -> String {
    format!("\"{}\"", v.replace('\\', "\\\\"))
}

const PSR: &str = r"PhpCsFixer\Fixer\Basic\PsrAutoloadingFixer";

#[test]
fn psr_autoloading_dir_prefixes_class_with_path() {
    assert_eq!(
        fix_file(
            PSR,
            r#"{"dir": "/project/Src"}"#,
            "<?php\nclass Foo\n{\n}\n",
            Some("/project/Src/App/Model/NoNs.php"),
        ),
        "<?php\nclass App_Model_NoNs\n{\n}\n"
    );
}

#[test]
fn psr_autoloading_dir_fixes_namespace_case() {
    assert_eq!(
        fix_file(
            PSR,
            r#"{"dir": "/project/Src"}"#,
            "<?php\nnamespace app\\model;\n\nclass Foo\n{\n}\n",
            Some("/project/Src/App/Model/User.php"),
        ),
        "<?php\nnamespace App\\Model;\n\nclass User\n{\n}\n"
    );
}

#[test]
fn psr_autoloading_dir_skips_files_outside() {
    let code = "<?php\nnamespace Other;\n\ninterface Wrong {}\n";
    assert_eq!(
        fix_file(
            PSR,
            r#"{"dir": "/project/Src"}"#,
            code,
            Some("/project/Other/Same.php"),
        ),
        code
    );
}

const AL1: &str = r#"<?php
$a = sizeof($b);
$c = join(',', $d);
$e = imap_header($f);
$g = pg_exec($h);
$i = ldap_close($j);
$k = mysqli_execute($l);
$m = oci_free_cursor($n);
$o = odbc_do($p);
$q = mbereg($r);
$s = openssl_get_publickey($t);
$u = sodium_crypto_scalarmult_base($v);
$w = read_exif_data($x);
ftp_quit($y);
posix_errno();
pcntl_errno();
mktime();
mktime(1);
gmmktime( );
\gmmktime(/* c */);
$z->sizeof();
\MKTIME();
"#;

const AS1: &str = r#"<?php
$a = [1, 2, [3, 4]];
$b = array(1, array(2));
[$c, $d] = $a;
[[$e, $f], $g] = $x;
foreach ($list as [$h, $i]) {}
foreach ($list as $k => [$h, [$i]]) {}
$j = $a[0][1];
$k = foo()[1];
$l = (object) ['a' => [1]];
$m = fn () => [];
function f(array $n = [], $o = [1 => ['x']]) { return [$n, $o]; }
#[Attr([1, 2])]
class A { const B = ['a', self::C['x']]; }
$p = "x$a[0] {$a[1]}";
['a' => $q, 'b' => [$r]] = $s;
$t = [[1, 2], [3, [4]]] + $u[[1][0]];
"#;

const AT1: &str = r#"<?php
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

const CC1: &str = r#"<?php
$a = TRUE; $b = False; $c = null; $d = NULL;
class A { const NULL = 1; function f(?string $x = Null): TRUE|null { return self::NULL; } }
foo(null: 1); $x instanceof NULL; new TRUE; \Foo\TRUE; TRUE\x(); $y = true;
"#;

const CN1: &str = r#"<?php
if ($a) {
    b();
} else {
    c();
}
if ($a) {
    b();
}
elseif ($c) {
    d();
}
else {
    e();
}
try {
    f();
} catch (E $e) {
} finally {
}
try {
    f();
}
catch (E $e) {
}
finally {
}
do {
    g();
} while ($x);
do {
    g();
}
while ($x);
    if ($a) {
        h();
    } else if ($b) { i(); } else { j(); }
while ($y) {
}
while ($z) {}
if ($a) {
} // comment
else {
}
"#;

const CP1: &str = r#"<?php
/* @var Foo $a */
$a = foo();
// @todo fix
$b = 1;
/* @todo fix */
$c = 2;
// @TODO upper
// second line
function f() {}
# @author me
class C {
    /* @var int */
    public $x;
    // @phpstan-ignore-next-line
    public $y;
    // plain
    // @see something
    public function m() {
        /* @var Bar $z */
        $z = 1;
        /* @fixme later @var Baz */
        return $z;
    }
}
/* @Todo mixed */
foreach ($a as $b) {}
"#;

const CP1B: &str = r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return ($a);
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return ($a) + 1;
}
function h() { return ($a and $b); }
die();
"#;

const CS1: &str = "<?php\n$a = (int)$b;\n$c = ( string )  $d;\n$e = (array)\n    $f;\n$g = (bool) $h;\n$i = (float)\t$j;\n$l = (object)[1];\n$m = ( int ) (string) ( BOOL )$n;\n";

const DA1: &str = r#"<?php
/**
 * @Foo({bar : "baz", "x" = 1, y: {z : 2, w = 3}})
 * @Bar(a = 1, b = {c: 2})
 * @author me {a : 1}
 * @Custom({a : 1})
 * @param {a : 1}
 */
class A
{
    /**
     * @ORM\Column(options={"default" : 0, "x" = 1})
     * @custom({k : 1})
     */
    public $x;
}
"#;

const EP1: &str = r#"<?php
echo 'a';
echo 'a', 'b';
echo foo('a', 'b');
echo [1, 2][0];
echo $a[1], 2;
print 'x';
$x = print 'y';
if ($a) echo 'z'; else echo 1, 2;
echo match($a) { 1 => 'a', 2 => 'b' };
echo $a ? 'b' : 'c' ?>
<?= 'q' ?>
<?php echo 'a' ?>
<?php echo 'a', 'b' ?>
<?php
ECHO "x";
echo ('a'), 'b';
echo "a{$b[1]}", $c;
"#;

const FI1: &str = r#"<?php
/** @internal */
class A {}
/**
 * @Internal
 * @ORM\Entity
 */
class B {}
class C {}
#[Internal]
class D {}
#[ORM\Entity]
/** @internal */
class E {}
/** @api */
class F {}
/** @custom */
#[Foo\Bar(1)]
readonly class G {}
/** @internal */
abstract class H {}
/** @final */
class I {}
#[Custom]
class J {}
// comment
class K {}
/** no tags */
class L {}
/** @internal */
final class M {}
$x = new class {};
#[Attr] /** @internal */ #[Other]
class N {}
"#;

const FM1: &str = r#"<?php
final class A {
    final public function a() {}
    final private function b() {}
}
class B {
    final public function a() {}
    final private function b() {}
    private final function c() {}
    final private function __construct() {}
    final protected static function d() {}
}
enum E {
    final public function a() {}
    final private function b() {}
}
abstract class C {
    final private static function e() {}
}
"#;

const FS1: &str = r#"<?php

namespace App;

abstract class A
{
    public function first()
    {
    }
    public function second()
    {
    }



    /**
     * Doc
     */
    #[Attr]
    private static function third(): void
    {
    }

    abstract protected function fourth(); // comment
}

function outside()
{
}
function outside2() {}

interface I
{

    public function a();


    public function b();

}
"#;

const FS2: &str = r#"<?php
class B {
    private $a;
    function one() {}
    function two() {}
    // trailing
}
class C {


    function only() {}


}
$x = function () {};
if (true) {
    function nested() {}
}
"#;

const LB1: &str = r#"<?php
while (foo()) {}
while (foo());
for ($i = 0; $i < 3; ++$i) {
}
for (;;);
foreach ($a as $b) {

}
foreach ($a as $b);
while ($x) { /* c */ }
do { x(); } while ($y);
do {} while ($y);
while ($z) ;
$o->while($a);
while (a()) // c
;
"#;

const LC1: &str = r#"<?php
for (;;) { a(); }
while (true) { b(); }
do { c(); } while (true);
for ( ; ; ) { d(); }
while ( true ) { e(); }
while (TRUE) { f(); }
while (1) { g(); }
do { h(); } while ($x);
for (/* c */;;) { i(); }
while (true /* c */) { j(); }
for ($i = 0;;) {}
"#;

const MV1: &str = r#"<?php

class A
{
    public $first;
    public $second;



    /**
     * Doc
     */

    protected $third;

    // comment
    #[Attr]
    private static ?int $fourth = 1, $fifth;
    public function m($param)
    {
        $local = 1;
    }
    var $afterMethod;
}

class B {


    public int $x;
    const C = 1;
    public readonly string $y;
}
trait T {
    private $t;

    private $u;
}
enum E {
    case A;
}
"#;

const NA1: &str = r#"<?php if ($a): ?>
<p>one</p>
<?php elseif ($b): ?>
<p>two</p>
<?php else: ?>
<p>three</p>
<?php endif; ?>
<?php foreach ($x as $y): echo $y; endforeach; ?>
"#;

const NB1: &str = r#"<?php
switch ($a) {
    case 1:
        foo();
    case 2:
        bar();
        // no break
    case 3:
        baz();
        // fall through
    case 4:
        qux();
        break;
    case 5:
        // FALL THROUGH
        x();
        /* fall through intentionally */
    case 6:
        y();
        // no break
    default:
        z();
        # Fall Through
}
switch ($b) {
    case 1:
        a();

    case 2:
    case 3:
        return;
        // fall through
    case 4:
        throw new E();
}
"#;

const NC1: &str = r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo PHP_EOL, M_PI, \PHP_VERSION, FOO, \FOO, \Bar\BAZ, null, NULL, true, \false, IMPORTED, E_ALL;
$a = [PHP_INT_MAX => MY_CONST, \MY_CONST => 1];
function f($x = PHP_EOL, $y = \CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . \M_PI . Null . TRUE; }
const LOCAL = 1;
echo LOCAL, True;
"#;

const NC2: &str = r#"<?php
namespace A {
    echo PHP_EOL, \FOO, M_PI, MY_CONST;
}
namespace {
    echo PHP_EOL, \FOO, MY_CONST;
}
namespace B\C {
    echo PHP_VERSION, \BAR, TRUE;
}
"#;

const NC3: &str = r#"<?php
echo PHP_EOL, \FOO, null, MY_CONST, \M_PI;
function g() { return [E_ALL, \OTHER, false, TRUE]; }
"#;

const NL1: &str = r#"<?php
$a = 1000000;
$b = 1_0_0_0;
$c = 0x1234abcd;
$d = 0b1111000011110000;
$e = 01234567;
$f = 0o1234567;
$g = 1234.56789;
$h = 1_234.567_89e1_000;
$i = 12345e-12345;
$k = "x {$a[10000]}";
$m = .12345;
$n = 12_34;
"#;

const NP1: &str = "<?php\n// comment\u{a0}here\n$a = \"foo\u{200b}bar\";\n$b = 'a\u{a0}b $x \\\\ \"q\"';\n$c = \"a\u{a0}{$d} b\u{202f} $e[1]\";\n$f = <<<EOT\nfoo\u{2060}bar $x\nEOT;\n$g = <<<'EOT'\nfoo\u{2007}bar $x\nEOT;\n$h\u{a0}= 1;\n/* x\u{200b} */\n?>\nhtml\u{a0}here\n";

const OI1: &str = r#"<?php
class A implements Zeta, alpha, Beta, \Ns\Gamma, Ns\Delta, B {}
interface I extends CC, a, BBB, Dddd {}
final class X extends Y implements
    LongInterfaceName,
    Sh,
    Medium,
    sh2
{
}
class W implements A, B {}
"#;

const OO1: &str = r#"<?php
$a -> b();
$a
    ->b()
    -> c ()
    ?->  d;
A :: b();
A
    ::c();
$x-> // comment
    y();
$x // comment
    ->y();
$x->
    z;
$a   ->b;
"#;

const OT1: &str = r#"<?php
class A {
    use Zeta;
    use alpha;
    use Beta, aleph, Gamma;
    use \Ns\Delta;
    // comment
    use B { foo as bar; }
    public $x;
    use c;
    use C;
}
"#;

const RA1: &str = r#"<?php
$a = rand();
$b = rand(1, 2);
$c = rand(1);
$d = getrandmax();
srand();
srand(5);
$e = mt_rand(1, 2);
$f = mt_rand();
$g = mt_rand(1);
$h = mt_getrandmax();
mt_srand(3);
$i = random_int(0, 9);
$j = \rand();
$k = $o->rand();
$l = RAND( );
$m = rand(/* c */);
"#;

const SE1: &str = r#"<?php
class A
{
    public $a, $b = [1, 2], $c;
    const X = 1, Y = 2;
    private const string Z = 'z', W = 'w';
    protected static ?int $d = null, $e;
    var $f, $g;
    public function m() { $x = 1; }
}
interface I { const A = 1, B = 2; }
"#;

const SQ1: &str = r#"<?php
$a  =  1;
$b=2;
$c   += 3;
$d = $a+$b  *  $c;
$e = $a
    + $b
    -
    $c;
$arr = [
    'a'   => 1,
    'bb'=>2,
];
$f = $a ?  $b :  $c;
$g = $a
    ? $b
    : $c;
$h = $a &&
    $b;
$i = $a   & $b;
$j = $a
    & $b;
$k
    = 5;
$l = $a // c
    + $b;
$m = $a +
    // c
    $b;
foreach ($arr as $k   => $v) {}
$n   .= 'x';
"#;

const ST1: &str = r#"<?php
if (strpos($haystack, $needle) === 0) {}
if (strpos($haystack, $needle) !== 0) {}
if (strpos($haystack, $needle) !== false) {}
if (strpos($haystack, $needle) === false) {}
if (stripos($haystack, $needle) === 0) {}
if (stripos($haystack, $needle) !== 0) {}
if (stripos($haystack, $needle) !== false) {}
if (stripos($haystack, $needle) === false) {}
if (0 === stripos($haystack, $needle)) {}
if (false !== \stripos($haystack, $needle)) {}
if (\stripos($haystack, $needle) === false) {}
if (\stripos( $haystack ,  $needle ) === false) {}
if (stripos($a . $b, foo($c, $d)) === 0) {}
if (stripos($a,$b) === 0) {}
if (stripos( $a /* c */, /* d */ $b ) !== false) {}
if (STRIPOS($a, strpos($b, $c) === 0 ? 'x' : 'y') !== false) {}
$x = stripos($a, $b,) === 0;
$y = stripos($a, $b, 1) === 0;
$z = $o->stripos($a, $b) === 0;
$w = stripos($a, [1, 2]) === 0 && strpos($q, stripos($r, $t) === false) !== false;
"#;

const TC1: &str = r#"<?php
$a = [
    1,
    2
];
$b = array(
    1,
    2
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1
    ]
);
$u = fn(
    $a
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#;

const UB1: &str = r#"<?php
namespace Foo {
    use A\{B};
    {
        echo 1;
    }
    function f() { { return 1; } }
}
"#;

const UB4: &str = r#"<?php
// c
namespace Foo // why
{
    class A {}
}
"#;

const VR1: &str = r#"<?php
abstract class A
{
    const X = 1;
    var $a;
    static $b;
    static public $c;
    function m() {}
    static function n() {}
    abstract static public function o();
    public function __construct(readonly int $p) {}
}
"#;

const WC1: &str = "<?php\n$a = [1,2,  3,\t4 , 5 ,6];\n$b = array(1,2,   3);\n$c = [\n    1,   // c\n    2,  /* d */  3,\n    4,   /* e */\n    5,\n];\n[$d,$e,   $f] = $a;\n$g = foo(1,2,   3);\n$h = [1,  [2,3,   4],  5];\n$i = [<<<EOT\nx\nEOT\n  , 2 ,   3];\n$j = [<<<'EOT'\nx\nEOT , 2];\n$k = array(1 , 2);\nforeach ($x as [$l ,  $m]) {}\n$n = [foo(1 , 2), fn($a , $b) => 1 , 3];\n";

#[test]
fn function_spacing_1() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacing": 1}"#,
            FS1,
        ),
        r#"<?php

namespace App;

abstract class A
{


    public function first()
    {
    }

    public function second()
    {
    }

    /**
     * Doc
     */
    #[Attr]
    private static function third(): void
    {
    }

    abstract protected function fourth(); // comment


}

function outside()
{
}

function outside2() {}

interface I
{


    public function a();

    public function b();


}
"#
    );
}

#[test]
fn function_spacing_2() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacing": 1}"#,
            FS2,
        ),
        r#"<?php
class B {
    private $a;

    function one() {}

    function two() {}

    // trailing
}
class C {


    function only() {}


}
$x = function () {};
if (true) {


    function nested() {}


}
"#
    );
}

#[test]
fn function_spacing_3() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacing": 1, "spacingBeforeFirst": 0, "spacingAfterLast": 0}"#,
            FS1,
        ),
        r#"<?php

namespace App;

abstract class A
{
    public function first()
    {
    }

    public function second()
    {
    }

    /**
     * Doc
     */
    #[Attr]
    private static function third(): void
    {
    }

    abstract protected function fourth(); // comment
}

function outside()
{
}

function outside2() {}

interface I
{
    public function a();

    public function b();
}
"#
    );
}

#[test]
fn function_spacing_4() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacing": 1, "spacingBeforeFirst": 0, "spacingAfterLast": 0}"#,
            FS2,
        ),
        r#"<?php
class B {
    private $a;

    function one() {}

    function two() {}

    // trailing
}
class C {
    function only() {}
}
$x = function () {};
if (true) {
    function nested() {}
}
"#
    );
}

#[test]
fn function_spacing_5() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacingBeforeFirst": 1}"#,
            FS1,
        ),
        r#"<?php

namespace App;

abstract class A
{

    public function first()
    {
    }


    public function second()
    {
    }


    /**
     * Doc
     */
    #[Attr]
    private static function third(): void
    {
    }


    abstract protected function fourth(); // comment


}


function outside()
{
}


function outside2() {}


interface I
{

    public function a();


    public function b();


}
"#
    );
}

#[test]
fn function_spacing_6() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacingBeforeFirst": 1}"#,
            FS2,
        ),
        r#"<?php
class B {
    private $a;


    function one() {}


    function two() {}


    // trailing
}
class C {

    function only() {}


}
$x = function () {};
if (true) {

    function nested() {}


}
"#
    );
}

#[test]
fn function_spacing_7() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacingAfterLast": 3}"#,
            FS1,
        ),
        r#"<?php

namespace App;

abstract class A
{


    public function first()
    {
    }


    public function second()
    {
    }


    /**
     * Doc
     */
    #[Attr]
    private static function third(): void
    {
    }


    abstract protected function fourth(); // comment



}


function outside()
{
}


function outside2() {}


interface I
{


    public function a();


    public function b();



}
"#
    );
}

#[test]
fn function_spacing_8() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacingAfterLast": 3}"#,
            FS2,
        ),
        r#"<?php
class B {
    private $a;


    function one() {}


    function two() {}


    // trailing
}
class C {


    function only() {}



}
$x = function () {};
if (true) {


    function nested() {}



}
"#
    );
}

#[test]
fn function_spacing_9() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacing": 0, "spacingBeforeFirst": 3, "spacingAfterLast": 1}"#,
            FS1,
        ),
        r#"<?php

namespace App;

abstract class A
{



    public function first()
    {
    }
    public function second()
    {
    }
    /**
     * Doc
     */
    #[Attr]
    private static function third(): void
    {
    }
    abstract protected function fourth(); // comment

}
function outside()
{
}
function outside2() {}
interface I
{



    public function a();
    public function b();

}
"#
    );
}

#[test]
fn function_spacing_10() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacing": 0, "spacingBeforeFirst": 3, "spacingAfterLast": 1}"#,
            FS2,
        ),
        r#"<?php
class B {
    private $a;
    function one() {}
    function two() {}
    // trailing
}
class C {



    function only() {}

}
$x = function () {};
if (true) {



    function nested() {}

}
"#
    );
}

#[test]
fn function_spacing_11() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacing": 1.0}"#,
            FS1,
        ),
        r#"<?php

namespace App;

abstract class A
{


    public function first()
    {
    }

    public function second()
    {
    }

    /**
     * Doc
     */
    #[Attr]
    private static function third(): void
    {
    }

    abstract protected function fourth(); // comment


}

function outside()
{
}

function outside2() {}

interface I
{


    public function a();

    public function b();


}
"#
    );
}

#[test]
fn function_spacing_12() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\FunctionSpacingSniff"#,
            r#"{"spacing": 1.0}"#,
            FS2,
        ),
        r#"<?php
class B {
    private $a;

    function one() {}

    function two() {}

    // trailing
}
class C {


    function only() {}


}
$x = function () {};
if (true) {


    function nested() {}


}
"#
    );
}

#[test]
fn member_var_spacing_1() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\MemberVarSpacingSniff"#,
            r#"{"spacing": 2}"#,
            MV1,
        ),
        r#"<?php

class A
{

    public $first;


    public $second;


    /**
     * Doc
     */
    protected $third;


    // comment
    #[Attr]
    private static ?int $fourth = 1, $fifth;
    public function m($param)
    {
        $local = 1;
    }
    var $afterMethod;
}

class B {

    public int $x;
    const C = 1;


    public readonly string $y;
}
trait T {

    private $t;


    private $u;
}
enum E {
    case A;
}
"#
    );
}

#[test]
fn member_var_spacing_2() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\MemberVarSpacingSniff"#,
            r#"{"spacingBeforeFirst": 0}"#,
            MV1,
        ),
        r#"<?php

class A
{
    public $first;

    public $second;

    /**
     * Doc
     */
    protected $third;

    // comment
    #[Attr]
    private static ?int $fourth = 1, $fifth;
    public function m($param)
    {
        $local = 1;
    }
    var $afterMethod;
}

class B {
    public int $x;
    const C = 1;

    public readonly string $y;
}
trait T {
    private $t;

    private $u;
}
enum E {
    case A;
}
"#
    );
}

#[test]
fn member_var_spacing_3() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\MemberVarSpacingSniff"#,
            r#"{"spacing": 0, "spacingBeforeFirst": 2}"#,
            MV1,
        ),
        r#"<?php

class A
{


    public $first;
    public $second;
    /**
     * Doc
     */
    protected $third;
    // comment
    #[Attr]
    private static ?int $fourth = 1, $fifth;
    public function m($param)
    {
        $local = 1;
    }
    var $afterMethod;
}

class B {


    public int $x;
    const C = 1;
    public readonly string $y;
}
trait T {


    private $t;
    private $u;
}
enum E {
    case A;
}
"#
    );
}

#[test]
fn member_var_spacing_4() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\MemberVarSpacingSniff"#,
            r#"{"spacing": 3, "spacingBeforeFirst": 0}"#,
            MV1,
        ),
        r#"<?php

class A
{
    public $first;



    public $second;



    /**
     * Doc
     */
    protected $third;



    // comment
    #[Attr]
    private static ?int $fourth = 1, $fifth;
    public function m($param)
    {
        $local = 1;
    }
    var $afterMethod;
}

class B {
    public int $x;
    const C = 1;



    public readonly string $y;
}
trait T {
    private $t;



    private $u;
}
enum E {
    case A;
}
"#
    );
}

#[test]
fn object_operator_spacing_1() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\ObjectOperatorSpacingSniff"#,
            r#"{"ignoreNewlines": true}"#,
            OO1,
        ),
        r#"<?php
$a->b();
$a
    ->b()
    ->c ()
    ?->d;
A::b();
A
    ::c();
$x->// comment
    y();
$x // comment
    ->y();
$x->
    z;
$a->b;
"#
    );
}

#[test]
fn squiz_operator_spacing_1() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\OperatorSpacingSniff"#,
            r#"{"ignoreNewlines": true}"#,
            SQ1,
        ),
        r#"<?php
$a  = 1;
$b = 2;
$c   += 3;
$d = $a + $b * $c;
$e = $a
    + $b
    -
    $c;
$arr = [
    'a'   => 1,
    'bb' => 2,
];
$f = $a ? $b : $c;
$g = $a
    ? $b
    : $c;
$h = $a &&
    $b;
$i = $a & $b;
$j = $a
    & $b;
$k
    = 5;
$l = $a // c
    + $b;
$m = $a +
    // c
    $b;
foreach ($arr as $k   => $v) {}
$n   .= 'x';
"#
    );
}

#[test]
fn squiz_operator_spacing_2() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\OperatorSpacingSniff"#,
            r#"{"ignoreSpacingBeforeAssignments": false}"#,
            SQ1,
        ),
        r#"<?php
$a = 1;
$b = 2;
$c += 3;
$d = $a + $b * $c;
$e = $a + $b - $c;
$arr = [
    'a' => 1,
    'bb' => 2,
];
$f = $a ? $b : $c;
$g = $a ? $b : $c;
$h = $a &&
    $b;
$i = $a & $b;
$j = $a
 & $b;
$k = 5;
$l = $a // c
    + $b;
$m = $a +
    // c
    $b;
foreach ($arr as $k => $v) {}
$n .= 'x';
"#
    );
}

#[test]
fn squiz_operator_spacing_3() {
    assert_eq!(
        fix(
            r#"PHP_CodeSniffer\Standards\Squiz\Sniffs\WhiteSpace\OperatorSpacingSniff"#,
            r#"{"ignoreNewlines": true, "ignoreSpacingBeforeAssignments": false}"#,
            SQ1,
        ),
        r#"<?php
$a = 1;
$b = 2;
$c += 3;
$d = $a + $b * $c;
$e = $a
    + $b
    -
    $c;
$arr = [
    'a' => 1,
    'bb' => 2,
];
$f = $a ? $b : $c;
$g = $a
    ? $b
    : $c;
$h = $a &&
    $b;
$i = $a & $b;
$j = $a
    & $b;
$k
    = 5;
$l = $a // c
    + $b;
$m = $a +
    // c
    $b;
foreach ($arr as $k => $v) {}
$n .= 'x';
"#
    );
}

#[test]
fn modernize_strpos_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\ModernizeStrposFixer"#,
            r#"{"modernize_stripos": true}"#,
            ST1,
        ),
        r#"<?php
if (str_starts_with($haystack, $needle)  ) {}
if (!str_starts_with($haystack, $needle)  ) {}
if (str_contains($haystack, $needle)  ) {}
if (!str_contains($haystack, $needle)  ) {}
if (str_starts_with(strtolower($haystack), strtolower($needle))  ) {}
if (!str_starts_with(strtolower($haystack), strtolower($needle))  ) {}
if (str_contains(strtolower($haystack), strtolower($needle))  ) {}
if (!str_contains(strtolower($haystack), strtolower($needle))  ) {}
if (  str_starts_with(strtolower($haystack), strtolower($needle))) {}
if (  \str_contains(\strtolower($haystack), \strtolower($needle))) {}
if (!\str_contains(\strtolower($haystack), \strtolower($needle))  ) {}
if (!\str_contains(\strtolower( $haystack ),  \strtolower($needle ))  ) {}
if (str_starts_with(strtolower($a . $b), strtolower(foo($c, $d)))  ) {}
if (str_starts_with(strtolower($a),strtolower($b))  ) {}
if (str_contains(strtolower( $a /* c */), /* d */ strtolower($b ))  ) {}
if (str_contains(strtolower($a), strtolower(str_starts_with($b, $c)   ? 'x' : 'y'))  ) {}
$x = str_starts_with(strtolower($a), strtolower($b,))  ;
$y = stripos($a, $b, 1) === 0;
$z = $o->stripos($a, $b) === 0;
$w = str_starts_with(strtolower($a), strtolower([1, 2]))   && str_contains($q, !str_contains(strtolower($r), strtolower($t))  )  ;
"#
    );
}

#[test]
fn no_alias_functions_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\NoAliasFunctionsFixer"#,
            r#"{"sets": ["@all"]}"#,
            AL1,
        ),
        r#"<?php
$a = count($b);
$c = implode(',', $d);
$e = imap_headerinfo($f);
$g = pg_query($h);
$i = ldap_unbind($j);
$k = mysqli_stmt_execute($l);
$m = oci_free_statement($n);
$o = odbc_exec($p);
$q = mb_ereg($r);
$s = openssl_pkey_get_public($t);
$u = sodium_crypto_box_publickey_from_secretkey($v);
$w = exif_read_data($x);
ftp_close($y);
posix_get_last_error();
pcntl_get_last_error();
time();
mktime(1);
time( );
\time(/* c */);
$z->sizeof();
\time();
"#
    );
}

#[test]
fn no_alias_functions_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\NoAliasFunctionsFixer"#,
            r#"{"sets": ["@time"]}"#,
            AL1,
        ),
        r#"<?php
$a = sizeof($b);
$c = join(',', $d);
$e = imap_header($f);
$g = pg_exec($h);
$i = ldap_close($j);
$k = mysqli_execute($l);
$m = oci_free_cursor($n);
$o = odbc_do($p);
$q = mbereg($r);
$s = openssl_get_publickey($t);
$u = sodium_crypto_scalarmult_base($v);
$w = read_exif_data($x);
ftp_quit($y);
posix_errno();
pcntl_errno();
time();
mktime(1);
time( );
\time(/* c */);
$z->sizeof();
\time();
"#
    );
}

#[test]
fn no_alias_functions_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\NoAliasFunctionsFixer"#,
            r#"{"sets": ["@internal", "@ldap", "@mysqli"]}"#,
            AL1,
        ),
        r#"<?php
$a = count($b);
$c = implode(',', $d);
$e = imap_header($f);
$g = pg_exec($h);
$i = ldap_unbind($j);
$k = mysqli_stmt_execute($l);
$m = oci_free_cursor($n);
$o = odbc_do($p);
$q = mbereg($r);
$s = openssl_get_publickey($t);
$u = sodium_crypto_scalarmult_base($v);
$w = read_exif_data($x);
ftp_quit($y);
posix_errno();
pcntl_errno();
mktime();
mktime(1);
gmmktime( );
\gmmktime(/* c */);
$z->sizeof();
\MKTIME();
"#
    );
}

#[test]
fn no_alias_functions_4() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\NoAliasFunctionsFixer"#,
            r#"{"sets": []}"#,
            AL1,
        ),
        r#"<?php
$a = sizeof($b);
$c = join(',', $d);
$e = imap_header($f);
$g = pg_exec($h);
$i = ldap_close($j);
$k = mysqli_execute($l);
$m = oci_free_cursor($n);
$o = odbc_do($p);
$q = mbereg($r);
$s = openssl_get_publickey($t);
$u = sodium_crypto_scalarmult_base($v);
$w = read_exif_data($x);
ftp_quit($y);
posix_errno();
pcntl_errno();
mktime();
mktime(1);
gmmktime( );
\gmmktime(/* c */);
$z->sizeof();
\MKTIME();
"#
    );
}

#[test]
fn no_alias_functions_5() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\NoAliasFunctionsFixer"#,
            r#"{"sets": {"0": "@pg", "2": "@time"}}"#,
            AL1,
        ),
        r#"<?php
$a = sizeof($b);
$c = join(',', $d);
$e = imap_header($f);
$g = pg_query($h);
$i = ldap_close($j);
$k = mysqli_execute($l);
$m = oci_free_cursor($n);
$o = odbc_do($p);
$q = mbereg($r);
$s = openssl_get_publickey($t);
$u = sodium_crypto_scalarmult_base($v);
$w = read_exif_data($x);
ftp_quit($y);
posix_errno();
pcntl_errno();
time();
mktime(1);
time( );
\time(/* c */);
$z->sizeof();
\time();
"#
    );
}

#[test]
fn no_alias_functions_6() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\NoAliasFunctionsFixer"#,
            r#"{"sets": ["@oci", "@odbc", "@mbreg", "@openssl", "@sodium", "@exif", "@ftp", "@posix", "@pcntl", "@IMAP"]}"#,
            AL1,
        ),
        r#"<?php
$a = sizeof($b);
$c = join(',', $d);
$e = imap_headerinfo($f);
$g = pg_exec($h);
$i = ldap_close($j);
$k = mysqli_execute($l);
$m = oci_free_statement($n);
$o = odbc_exec($p);
$q = mb_ereg($r);
$s = openssl_pkey_get_public($t);
$u = sodium_crypto_box_publickey_from_secretkey($v);
$w = exif_read_data($x);
ftp_close($y);
posix_get_last_error();
pcntl_get_last_error();
mktime();
mktime(1);
gmmktime( );
\gmmktime(/* c */);
$z->sizeof();
\MKTIME();
"#
    );
}

#[test]
fn no_alias_functions_7() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\NoAliasFunctionsFixer"#,
            r#"{"sets": ["@snmp"]}"#,
            AL1,
        ),
        r#"<?php
$a = sizeof($b);
$c = join(',', $d);
$e = imap_header($f);
$g = pg_exec($h);
$i = ldap_close($j);
$k = mysqli_execute($l);
$m = oci_free_cursor($n);
$o = odbc_do($p);
$q = mbereg($r);
$s = openssl_get_publickey($t);
$u = sodium_crypto_scalarmult_base($v);
$w = read_exif_data($x);
ftp_quit($y);
posix_errno();
pcntl_errno();
mktime();
mktime(1);
gmmktime( );
\gmmktime(/* c */);
$z->sizeof();
\MKTIME();
"#
    );
}

#[test]
fn no_mixed_echo_print_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\NoMixedEchoPrintFixer"#,
            r#"{"use": "print"}"#,
            EP1,
        ),
        r#"<?php
print 'a';
echo 'a', 'b';
print foo('a', 'b');
print [1, 2][0];
echo $a[1], 2;
print 'x';
$x = print 'y';
if ($a) print 'z'; else echo 1, 2;
echo match($a) { 1 => 'a', 2 => 'b' };
print $a ? 'b' : 'c' ?>
<?= 'q' ?>
<?php print 'a' ?>
<?php echo 'a', 'b' ?>
<?php
print "x";
echo ('a'), 'b';
echo "a{$b[1]}", $c;
"#
    );
}

#[test]
fn random_api_migration_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\RandomApiMigrationFixer"#,
            r#"{"replacements": {"rand": "random_int"}}"#,
            RA1,
        ),
        r#"<?php
$a = random_int(0, getrandmax());
$b = random_int(1, 2);
$c = rand(1);
$d = getrandmax();
srand();
srand(5);
$e = mt_rand(1, 2);
$f = mt_rand();
$g = mt_rand(1);
$h = mt_getrandmax();
mt_srand(3);
$i = random_int(0, 9);
$j = \rand();
$k = $o->rand();
$l = RAND( );
$m = rand(/* c */);
"#
    );
}

#[test]
fn random_api_migration_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\RandomApiMigrationFixer"#,
            r#"{"replacements": {"mt_rand": "random_int", "rand": "random_int"}}"#,
            RA1,
        ),
        r#"<?php
$a = random_int(0, getrandmax());
$b = random_int(1, 2);
$c = rand(1);
$d = getrandmax();
srand();
srand(5);
$e = random_int(1, 2);
$f = mt_rand();
$g = mt_rand(1);
$h = mt_getrandmax();
mt_srand(3);
$i = random_int(0, 9);
$j = \rand();
$k = $o->rand();
$l = RAND( );
$m = rand(/* c */);
"#
    );
}

#[test]
fn random_api_migration_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\RandomApiMigrationFixer"#,
            r#"{"replacements": {"getrandmax": "mt_getrandmax", "rand": "rand", "srand": "mt_srand", "mt_rand": "rand"}}"#,
            RA1,
        ),
        r#"<?php
$a = rand();
$b = rand(1, 2);
$c = rand(1);
$d = mt_getrandmax();
mt_srand();
mt_srand(5);
$e = rand(1, 2);
$f = mt_rand();
$g = mt_rand(1);
$h = mt_getrandmax();
mt_srand(3);
$i = random_int(0, 9);
$j = \rand();
$k = $o->rand();
$l = RAND( );
$m = rand(/* c */);
"#
    );
}

#[test]
fn random_api_migration_4() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Alias\RandomApiMigrationFixer"#,
            r#"{"replacements": {"random_int": "mt_rand", "mt_srand": "srand", "mt_getrandmax": "getrandmax"}}"#,
            RA1,
        ),
        r#"<?php
$a = rand();
$b = rand(1, 2);
$c = rand(1);
$d = getrandmax();
srand();
srand(5);
$e = mt_rand(1, 2);
$f = mt_rand();
$g = mt_rand(1);
$h = getrandmax();
srand(3);
$i = mt_rand(0, 9);
$j = \rand();
$k = $o->rand();
$l = RAND( );
$m = rand(/* c */);
"#
    );
}

#[test]
fn array_syntax_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ArrayNotation\ArraySyntaxFixer"#,
            r#"{"syntax": "long"}"#,
            AS1,
        ),
        r#"<?php
$a = array(1, 2, array(3, 4));
$b = array(1, array(2));
[$c, $d] = $a;
[[$e, $f], $g] = $x;
foreach ($list as [$h, $i]) {}
foreach ($list as $k => [$h, [$i]]) {}
$j = $a[0][1];
$k = foo()[1];
$l = (object) array('a' => array(1));
$m = fn () => array();
function f(array $n = array(), $o = array(1 => array('x'))) { return array($n, $o); }
#[Attr(array(1, 2))]
class A { const B = array('a', self::C['x']); }
$p = "x$a[0] {$a[1]}";
['a' => $q, 'b' => [$r]] = $s;
$t = array(array(1, 2), array(3, array(4))) + $u[array(1)[0]];
"#
    );
}

#[test]
fn no_whitespace_before_comma_in_array_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ArrayNotation\NoWhitespaceBeforeCommaInArrayFixer"#,
            r#"{"after_heredoc": true}"#,
            WC1,
        ),
        "<?php\n$a = [1,2,  3,\t4, 5,6];\n$b = array(1,2,   3);\n$c = [\n    1,   // c\n    2,  /* d */  3,\n    4,   /* e */\n    5,\n];\n[$d,$e,   $f] = $a;\n$g = foo(1,2,   3);\n$h = [1,  [2,3,   4],  5];\n$i = [<<<EOT\nx\nEOT\n  , 2,   3];\n$j = [<<<'EOT'\nx\nEOT, 2];\n$k = array(1 , 2);\nforeach ($x as [$l ,  $m]) {}\n$n = [foo(1 , 2), fn($a , $b) => 1, 3];\n"
    );
}

#[test]
fn whitespace_after_comma_in_array_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ArrayNotation\WhitespaceAfterCommaInArrayFixer"#,
            r#"{"ensure_single_space": true}"#,
            WC1,
        ),
        r#"<?php
$a = [1, 2, 3, 4 , 5 , 6];
$b = array(1,2,   3);
$c = [
    1,   // c
    2, /* d */  3,
    4,   /* e */
    5,
];
[$d,$e,   $f] = $a;
$g = foo(1,2,   3);
$h = [1, [2, 3, 4], 5];
$i = [<<<EOT
x
EOT
  , 2 , 3];
$j = [<<<'EOT'
x
EOT , 2];
$k = array(1 , 2);
foreach ($x as [$l ,  $m]) {}
$n = [foo(1 , 2), fn($a , $b) => 1 , 3];
"#
    );
}

#[test]
fn attribute_empty_parentheses_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\AttributeNotation\AttributeEmptyParenthesesFixer"#,
            r#"{"use_parentheses": true}"#,
            AT1,
        ),
        r#"<?php
#[Foo()]
#[Bar()]
#[Baz(1)]
#[A(), B(), C(2), D()]
#[\Ns\E(), Ns\F ()]
#[
    G(),
    H(),
]
class X
{
    #[Z(), Y()] #[W()]
    public function m(#[SensitiveParameter()] $p, #[Q()] $r) {}
}
"#
    );
}

#[test]
fn ordered_attributes_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\AttributeNotation\OrderedAttributesFixer"#,
            r#"{"sort_algorithm": "custom", "order": ["B", "A"]}"#,
            AT1,
        ),
        r#"<?php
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
"#
    );
}

#[test]
fn no_trailing_comma_in_singleline_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer"#,
            r#"{"elements": ["arguments"]}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2
];
$b = array(
    1,
    2
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2,];
$j = foo(1, 2);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1
    ]
);
$u = fn(
    $a
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b) {}
$v = static fn($a,) => $f()(1);
$w = $x[
    1
];
"#
    );
}

#[test]
fn no_trailing_comma_in_singleline_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer"#,
            r#"{"elements": ["array"]}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2
];
$b = array(
    1,
    2
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n
) = $a;
use Foo\{A, B,};
$o = array(1, 2);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1
    ]
);
$u = fn(
    $a
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn no_trailing_comma_in_singleline_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer"#,
            r#"{"elements": ["array_destructuring"]}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2
];
$b = array(
    1,
    2
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l] = $a;
list($m, $n) = $a;
list(
    $m,
    $n
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1
    ]
);
$u = fn(
    $a
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn no_trailing_comma_in_singleline_4() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer"#,
            r#"{"elements": ["group_import"]}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2
];
$b = array(
    1,
    2
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n
) = $a;
use Foo\{A, B};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1
    ]
);
$u = fn(
    $a
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn no_trailing_comma_in_singleline_5() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NoTrailingCommaInSinglelineFixer"#,
            r#"{"elements": []}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2
];
$b = array(
    1,
    2
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1
    ]
);
$u = fn(
    $a
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn trailing_comma_in_multiline_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer"#,
            r#"{"after_heredoc": true}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2,
];
$b = array(
    1,
    2
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT,
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1,
    ]
);
$u = fn(
    $a
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn trailing_comma_in_multiline_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer"#,
            r#"{"elements": ["arrays"]}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2,
];
$b = array(
    1,
    2,
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1,
    ]
);
$u = fn(
    $a
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn trailing_comma_in_multiline_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer"#,
            r#"{"elements": ["arguments"]}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2
];
$b = array(
    1,
    2
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2,
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n,
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1,
);
$r = $s->t(
    [
        1
    ],
);
$u = fn(
    $a
) => 1;
isset(
    $a,
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn trailing_comma_in_multiline_4() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer"#,
            r#"{"elements": ["parameters"]}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2
];
$b = array(
    1,
    2
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b,
) {}
$g = function (
    $a,
    $b,
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1
    ]
);
$u = fn(
    $a,
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn trailing_comma_in_multiline_5() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer"#,
            r#"{"elements": ["match"]}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2
];
$b = array(
    1,
    2
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4,
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1
    ]
);
$u = fn(
    $a
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn trailing_comma_in_multiline_6() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer"#,
            r#"{"elements": ["array_destructuring"]}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2
];
$b = array(
    1,
    2
);
[
    $c,
    $d,
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n,
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1
    ]
);
$u = fn(
    $a
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn trailing_comma_in_multiline_7() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer"#,
            r#"{"elements": ["arrays", "arguments", "parameters", "match", "array_destructuring"], "after_heredoc": true}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2,
];
$b = array(
    1,
    2,
);
[
    $c,
    $d,
] = $a;
foo(
    1,
    2,
);
function f(
    $a,
    $b,
) {}
$g = function (
    $a,
    $b,
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4,
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n,
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT,
];
$q = new Foo(
    1,
);
$r = $s->t(
    [
        1,
    ],
);
$u = fn(
    $a,
) => 1;
isset(
    $a,
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn trailing_comma_in_multiline_8() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\TrailingCommaInMultilineFixer"#,
            r#"{"elements": []}"#,
            TC1,
        ),
        r#"<?php
$a = [
    1,
    2
];
$b = array(
    1,
    2
);
[
    $c,
    $d
] = $a;
foo(
    1,
    2
);
function f(
    $a,
    $b
) {}
$g = function (
    $a,
    $b
) use (
    $c,
    $d
) {};
$h = match ($a) {
    1 => 2,
    3 => 4
};
$i = [1, 2,];
$j = foo(1, 2,);
[$k, $l,] = $a;
list($m, $n,) = $a;
list(
    $m,
    $n
) = $a;
use Foo\{A, B,};
$o = array(1, 2,);
$p = [
    <<<EOT
x
EOT
];
$q = new Foo(
    1
);
$r = $s->t(
    [
        1
    ]
);
$u = fn(
    $a
) => 1;
isset(
    $a
);
#[Attr(1, 2,)]
function g($a, $b,) {}
$v = static fn($a,) => $f()(1,);
$w = $x[
    1
];
"#
    );
}

#[test]
fn non_printable_character_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NonPrintableCharacterFixer"#,
            r#"{"use_escape_sequences_in_strings": false}"#,
            NP1,
        ),
        "<?php\n// comment here\n$a = \"foobar\";\n$b = 'a b $x \\\\ \"q\"';\n$c = \"a {$d} b  $e[1]\";\n$f = <<<EOT\nfoobar $x\nEOT;\n$g = <<<'EOT'\nfoo bar $x\nEOT;\n$h\u{a0}= 1;\n/* x */\n?>\nhtml here\n"
    );
}

#[test]
fn numeric_literal_separator_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NumericLiteralSeparatorFixer"#,
            r#"{"strategy": "no_separator"}"#,
            NL1,
        ),
        r#"<?php
$a = 1000000;
$b = 1000;
$c = 0x1234abcd;
$d = 0b1111000011110000;
$e = 01234567;
$f = 0o1234567;
$g = 1234.56789;
$h = 1234.56789e1000;
$i = 12345e-12345;
$k = "x {$a[10000]}";
$m = .12345;
$n = 1234;
"#
    );
}

#[test]
fn numeric_literal_separator_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NumericLiteralSeparatorFixer"#,
            r#"{"override_existing": true}"#,
            NL1,
        ),
        r#"<?php
$a = 1_000_000;
$b = 1_000;
$c = 0x12_34_ab_cd;
$d = 0b11110000_11110000;
$e = 01_234_567;
$f = 0o1_234_567;
$g = 1_234.567_89;
$h = 1_234.567_89e1_000;
$i = 12_345e-12_345;
$k = "x {$a[10_000]}";
$m = .123_45;
$n = 1_234;
"#
    );
}

#[test]
fn numeric_literal_separator_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NumericLiteralSeparatorFixer"#,
            r#"{"strategy": "use_separator", "override_existing": true}"#,
            NL1,
        ),
        r#"<?php
$a = 1_000_000;
$b = 1_000;
$c = 0x12_34_ab_cd;
$d = 0b11110000_11110000;
$e = 01_234_567;
$f = 0o1_234_567;
$g = 1_234.567_89;
$h = 1_234.567_89e1_000;
$i = 12_345e-12_345;
$k = "x {$a[10_000]}";
$m = .123_45;
$n = 1_234;
"#
    );
}

#[test]
fn numeric_literal_separator_4() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Basic\NumericLiteralSeparatorFixer"#,
            r#"{"strategy": "no_separator", "override_existing": true}"#,
            NL1,
        ),
        r#"<?php
$a = 1000000;
$b = 1000;
$c = 0x1234abcd;
$d = 0b1111000011110000;
$e = 01234567;
$f = 0o1234567;
$g = 1234.56789;
$h = 1234.56789e1000;
$i = 12345e-12345;
$k = "x {$a[10000]}";
$m = .12345;
$n = 1234;
"#
    );
}

#[test]
fn constant_case_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Casing\ConstantCaseFixer"#,
            r#"{"case": "upper"}"#,
            CC1,
        ),
        r#"<?php
$a = TRUE; $b = FALSE; $c = NULL; $d = NULL;
class A { const NULL = 1; function f(?string $x = NULL): TRUE|NULL { return self::NULL; } }
foo(null: 1); $x instanceof NULL; new TRUE; \Foo\TRUE; TRUE\x(); $y = TRUE;
"#
    );
}

#[test]
fn cast_spaces_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\CastNotation\CastSpacesFixer"#,
            r#"{"space": "none"}"#,
            CS1,
        ),
        r#"<?php
$a = (int)$b;
$c = (string)$d;
$e = (array)$f;
$g = (bool)$h;
$i = (float)$j;
$l = (object)[1];
$m = (int)(string) ( BOOL )$n;
"#
    );
}

#[test]
fn final_internal_class_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
            r#"{"include": ["custom", "Api"]}"#,
            FI1,
        ),
        r#"<?php
/** @internal */
class A {}
/**
 * @Internal
 * @ORM\Entity
 */
class B {}
class C {}
#[Internal]
class D {}
#[ORM\Entity]
/** @internal */
class E {}
/** @api */
final class F {}
/** @custom */
#[Foo\Bar(1)]
readonly final class G {}
/** @internal */
abstract class H {}
/** @final */
class I {}
#[Custom]
final class J {}
// comment
class K {}
/** no tags */
class L {}
/** @internal */
final class M {}
$x = new class {};
#[Attr] /** @internal */ #[Other]
class N {}
"#
    );
}

#[test]
fn final_internal_class_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
            r#"{"exclude": ["@custom", "internal"]}"#,
            FI1,
        ),
        r#"<?php
/** @internal */
class A {}
/**
 * @Internal
 * @ORM\Entity
 */
class B {}
class C {}
#[Internal]
class D {}
#[ORM\Entity]
/** @internal */
class E {}
/** @api */
class F {}
/** @custom */
#[Foo\Bar(1)]
readonly class G {}
/** @internal */
abstract class H {}
/** @final */
class I {}
#[Custom]
class J {}
// comment
class K {}
/** no tags */
class L {}
/** @internal */
final class M {}
$x = new class {};
#[Attr] /** @internal */ #[Other]
class N {}
"#
    );
}

#[test]
fn final_internal_class_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
            r#"{"include": []}"#,
            FI1,
        ),
        r#"<?php
/** @internal */
final class A {}
/**
 * @Internal
 * @ORM\Entity
 */
class B {}
class C {}
#[Internal]
final class D {}
#[ORM\Entity]
/** @internal */
class E {}
/** @api */
final class F {}
/** @custom */
#[Foo\Bar(1)]
readonly final class G {}
/** @internal */
abstract class H {}
/** @final */
class I {}
#[Custom]
final class J {}
// comment
class K {}
/** no tags */
final class L {}
/** @internal */
final class M {}
$x = new class {};
#[Attr] /** @internal */ #[Other]
final class N {}
"#
    );
}

#[test]
fn final_internal_class_4() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
            r#"{"include": [], "exclude": []}"#,
            FI1,
        ),
        r#"<?php
/** @internal */
final class A {}
/**
 * @Internal
 * @ORM\Entity
 */
final class B {}
class C {}
#[Internal]
final class D {}
#[ORM\Entity]
/** @internal */
final class E {}
/** @api */
final class F {}
/** @custom */
#[Foo\Bar(1)]
readonly final class G {}
/** @internal */
abstract class H {}
/** @final */
final class I {}
#[Custom]
final class J {}
// comment
class K {}
/** no tags */
final class L {}
/** @internal */
final class M {}
$x = new class {};
#[Attr] /** @internal */ #[Other]
final class N {}
"#
    );
}

#[test]
fn final_internal_class_5() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
            r#"{"consider_absent_docblock_as_internal_class": true}"#,
            FI1,
        ),
        r#"<?php
/** @internal */
final class A {}
/**
 * @Internal
 * @ORM\Entity
 */
class B {}
final class C {}
#[Internal]
final class D {}
#[ORM\Entity]
/** @internal */
class E {}
/** @api */
class F {}
/** @custom */
#[Foo\Bar(1)]
readonly class G {}
/** @internal */
abstract class H {}
/** @final */
class I {}
#[Custom]
class J {}
// comment
final class K {}
/** no tags */
class L {}
/** @internal */
final class M {}
$x = new class {};
#[Attr] /** @internal */ #[Other]
final class N {}
"#
    );
}

#[test]
fn final_internal_class_6() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
            r#"{"consider_absent_docblock_as_internal_class": true, "include": ["nothing"]}"#,
            FI1,
        ),
        r#"<?php
/** @internal */
class A {}
/**
 * @Internal
 * @ORM\Entity
 */
class B {}
final class C {}
#[Internal]
class D {}
#[ORM\Entity]
/** @internal */
class E {}
/** @api */
class F {}
/** @custom */
#[Foo\Bar(1)]
readonly class G {}
/** @internal */
abstract class H {}
/** @final */
class I {}
#[Custom]
class J {}
// comment
final class K {}
/** no tags */
class L {}
/** @internal */
final class M {}
$x = new class {};
#[Attr] /** @internal */ #[Other]
class N {}
"#
    );
}

#[test]
fn final_internal_class_7() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
            r#"{"annotation_include": ["@internal", "custom"]}"#,
            FI1,
        ),
        r#"<?php
/** @internal */
final class A {}
/**
 * @Internal
 * @ORM\Entity
 */
class B {}
class C {}
#[Internal]
class D {}
#[ORM\Entity]
/** @internal */
final class E {}
/** @api */
class F {}
/** @custom */
#[Foo\Bar(1)]
readonly class G {}
/** @internal */
abstract class H {}
/** @final */
class I {}
#[Custom]
class J {}
// comment
class K {}
/** no tags */
class L {}
/** @internal */
final class M {}
$x = new class {};
#[Attr] /** @internal */ #[Other]
class N {}
"#
    );
}

#[test]
fn final_internal_class_8() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
            r#"{"annotation_exclude": ["@api"]}"#,
            FI1,
        ),
        r#"<?php
/** @internal */
final class A {}
/**
 * @Internal
 * @ORM\Entity
 */
final class B {}
class C {}
#[Internal]
class D {}
#[ORM\Entity]
/** @internal */
final class E {}
/** @api */
class F {}
/** @custom */
#[Foo\Bar(1)]
readonly class G {}
/** @internal */
abstract class H {}
/** @final */
class I {}
#[Custom]
class J {}
// comment
class K {}
/** no tags */
class L {}
/** @internal */
final class M {}
$x = new class {};
#[Attr] /** @internal */ #[Other]
class N {}
"#
    );
}

#[test]
fn final_internal_class_9() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
            r#"{"annotation_include": ["internal"], "annotation_exclude": ["final"], "include": ["x"], "exclude": ["y"]}"#,
            FI1,
        ),
        r#"<?php
/** @internal */
final class A {}
/**
 * @Internal
 * @ORM\Entity
 */
final class B {}
class C {}
#[Internal]
class D {}
#[ORM\Entity]
/** @internal */
final class E {}
/** @api */
class F {}
/** @custom */
#[Foo\Bar(1)]
readonly class G {}
/** @internal */
abstract class H {}
/** @final */
class I {}
#[Custom]
class J {}
// comment
class K {}
/** no tags */
class L {}
/** @internal */
final class M {}
$x = new class {};
#[Attr] /** @internal */ #[Other]
class N {}
"#
    );
}

#[test]
fn final_internal_class_10() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\FinalInternalClassFixer"#,
            r#"{"include": ["Foo\\Bar"], "exclude": ["Other"]}"#,
            FI1,
        ),
        r#"<?php
/** @internal */
class A {}
/**
 * @Internal
 * @ORM\Entity
 */
class B {}
class C {}
#[Internal]
class D {}
#[ORM\Entity]
/** @internal */
class E {}
/** @api */
class F {}
/** @custom */
#[Foo\Bar(1)]
readonly final class G {}
/** @internal */
abstract class H {}
/** @final */
class I {}
#[Custom]
class J {}
// comment
class K {}
/** no tags */
class L {}
/** @internal */
final class M {}
$x = new class {};
#[Attr] /** @internal */ #[Other]
class N {}
"#
    );
}

#[test]
fn no_unneeded_final_method_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\NoUnneededFinalMethodFixer"#,
            r#"{"private_methods": false}"#,
            FM1,
        ),
        r#"<?php
final class A {
    public function a() {}
    private function b() {}
}
class B {
    final public function a() {}
    final private function b() {}
    private final function c() {}
    final private function __construct() {}
    final protected static function d() {}
}
enum E {
    public function a() {}
    private function b() {}
}
abstract class C {
    final private static function e() {}
}
"#
    );
}

#[test]
fn ordered_interfaces_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedInterfacesFixer"#,
            r#"{"order": "length"}"#,
            OI1,
        ),
        r#"<?php
class A implements B, Zeta, Beta, alpha, Ns\Delta, \Ns\Gamma {}
interface I extends a, CC, BBB, Dddd {}
final class X extends Y implements
    Sh,
    sh2,
    Medium,
    LongInterfaceName
{
}
class W implements A, B {}
"#
    );
}

#[test]
fn ordered_interfaces_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedInterfacesFixer"#,
            r#"{"direction": "descend"}"#,
            OI1,
        ),
        r#"<?php
class A implements Zeta, Ns\Delta, Beta, B, alpha, \Ns\Gamma {}
interface I extends Dddd, CC, BBB, a {}
final class X extends Y implements
    sh2,
    Sh,
    Medium,
    LongInterfaceName
{
}
class W implements B, A {}
"#
    );
}

#[test]
fn ordered_interfaces_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedInterfacesFixer"#,
            r#"{"case_sensitive": true}"#,
            OI1,
        ),
        r#"<?php
class A implements \Ns\Gamma, B, Beta, Ns\Delta, Zeta, alpha {}
interface I extends BBB, CC, Dddd, a {}
final class X extends Y implements
    LongInterfaceName,
    Medium,
    Sh,
    sh2
{
}
class W implements A, B {}
"#
    );
}

#[test]
fn ordered_interfaces_4() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedInterfacesFixer"#,
            r#"{"order": "length", "direction": "descend"}"#,
            OI1,
        ),
        r#"<?php
class A implements \Ns\Gamma, Ns\Delta, alpha, Zeta, Beta, B {}
interface I extends Dddd, BBB, CC, a {}
final class X extends Y implements
    LongInterfaceName,
    Medium,
    sh2,
    Sh
{
}
class W implements A, B {}
"#
    );
}

#[test]
fn ordered_interfaces_5() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedInterfacesFixer"#,
            r#"{"case_sensitive": true, "direction": "descend"}"#,
            OI1,
        ),
        r#"<?php
class A implements alpha, Zeta, Ns\Delta, Beta, B, \Ns\Gamma {}
interface I extends a, Dddd, CC, BBB {}
final class X extends Y implements
    sh2,
    Sh,
    Medium,
    LongInterfaceName
{
}
class W implements B, A {}
"#
    );
}

#[test]
fn ordered_traits_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\OrderedTraitsFixer"#,
            r#"{"case_sensitive": true}"#,
            OT1,
        ),
        r#"<?php
class A {
    // comment
    use B { foo as bar; }
    use Beta, Gamma, aleph;
    use \Ns\Delta;
    use Zeta;
    use alpha;
    public $x;
    use C;
    use c;
}
"#
    );
}

#[test]
fn single_class_element_per_statement_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\SingleClassElementPerStatementFixer"#,
            r#"{"elements": ["const"]}"#,
            SE1,
        ),
        r#"<?php
class A
{
    public $a, $b = [1, 2], $c;
    const X = 1;
    const Y = 2;
    private const string Z = 'z';
    private const string W = 'w';
    protected static ?int $d = null, $e;
    var $f, $g;
    public function m() { $x = 1; }
}
interface I { const A = 1;
const B = 2; }
"#
    );
}

#[test]
fn single_class_element_per_statement_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\SingleClassElementPerStatementFixer"#,
            r#"{"elements": ["property"]}"#,
            SE1,
        ),
        r#"<?php
class A
{
    public $a;
    public $b = [1, 2];
    public $c;
    const X = 1, Y = 2;
    private const string Z = 'z', W = 'w';
    protected static ?int $d = null;
    protected static ?int $e;
    var $f;
    var $g;
    public function m() { $x = 1; }
}
interface I { const A = 1, B = 2; }
"#
    );
}

#[test]
fn single_class_element_per_statement_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\SingleClassElementPerStatementFixer"#,
            r#"{"elements": []}"#,
            SE1,
        ),
        r#"<?php
class A
{
    public $a, $b = [1, 2], $c;
    const X = 1, Y = 2;
    private const string Z = 'z', W = 'w';
    protected static ?int $d = null, $e;
    var $f, $g;
    public function m() { $x = 1; }
}
interface I { const A = 1, B = 2; }
"#
    );
}

#[test]
fn visibility_required_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\VisibilityRequiredFixer"#,
            r#"{"elements": ["const"]}"#,
            VR1,
        ),
        r#"<?php
abstract class A
{
    public const X = 1;
    var $a;
    static $b;
    static public $c;
    function m() {}
    static function n() {}
    abstract static public function o();
    public function __construct(readonly int $p) {}
}
"#
    );
}

#[test]
fn visibility_required_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\VisibilityRequiredFixer"#,
            r#"{"elements": ["property"]}"#,
            VR1,
        ),
        r#"<?php
abstract class A
{
    const X = 1;
    public $a;
    public static $b;
    public static $c;
    function m() {}
    static function n() {}
    abstract static public function o();
    public function __construct(public readonly int $p) {}
}
"#
    );
}

#[test]
fn visibility_required_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\VisibilityRequiredFixer"#,
            r#"{"elements": ["method"]}"#,
            VR1,
        ),
        r#"<?php
abstract class A
{
    const X = 1;
    var $a;
    static $b;
    static public $c;
    public function m() {}
    public static function n() {}
    abstract public static function o();
    public function __construct(readonly int $p) {}
}
"#
    );
}

#[test]
fn visibility_required_4() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\VisibilityRequiredFixer"#,
            r#"{"elements": ["property", "method"]}"#,
            VR1,
        ),
        r#"<?php
abstract class A
{
    const X = 1;
    public $a;
    public static $b;
    public static $c;
    public function m() {}
    public static function n() {}
    abstract public static function o();
    public function __construct(public readonly int $p) {}
}
"#
    );
}

#[test]
fn visibility_required_5() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ClassNotation\VisibilityRequiredFixer"#,
            r#"{"elements": []}"#,
            VR1,
        ),
        r#"<?php
abstract class A
{
    const X = 1;
    var $a;
    static $b;
    static public $c;
    function m() {}
    static function n() {}
    abstract static public function o();
    public function __construct(readonly int $p) {}
}
"#
    );
}

#[test]
fn comment_to_phpdoc_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Comment\CommentToPhpdocFixer"#,
            r#"{"ignored_tags": ["todo"]}"#,
            CP1,
        ),
        r#"<?php
/* @var Foo $a */
$a = foo();
// @todo fix
$b = 1;
/* @todo fix */
$c = 2;
// @TODO upper
// second line
function f() {}
/** @author me */
class C {
    /** @var int */
    public $x;
    // @phpstan-ignore-next-line
    public $y;
    /**
     * plain
     * @see something
     */
    public function m() {
        /** @var Bar $z */
        $z = 1;
        /* @fixme later @var Baz */
        return $z;
    }
}
/* @Todo mixed */
foreach ($a as $b) {}
"#
    );
}

#[test]
fn comment_to_phpdoc_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Comment\CommentToPhpdocFixer"#,
            r#"{"ignored_tags": ["TODO", "var", "Author"]}"#,
            CP1,
        ),
        r#"<?php
/* @var Foo $a */
$a = foo();
// @todo fix
$b = 1;
/* @todo fix */
$c = 2;
// @TODO upper
// second line
function f() {}
# @author me
class C {
    /* @var int */
    public $x;
    // @phpstan-ignore-next-line
    public $y;
    /**
     * plain
     * @see something
     */
    public function m() {
        /* @var Bar $z */
        $z = 1;
        /* @fixme later @var Baz */
        return $z;
    }
}
/* @Todo mixed */
foreach ($a as $b) {}
"#
    );
}

#[test]
fn comment_to_phpdoc_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\Comment\CommentToPhpdocFixer"#,
            r#"{"ignored_tags": ["fixme", "see"]}"#,
            CP1,
        ),
        r#"<?php
/* @var Foo $a */
$a = foo();
/** @todo fix */
$b = 1;
/** @todo fix */
$c = 2;
/**
 * @TODO upper
 * second line
 */
function f() {}
/** @author me */
class C {
    /** @var int */
    public $x;
    // @phpstan-ignore-next-line
    public $y;
    // plain
    // @see something
    public function m() {
        /** @var Bar $z */
        $z = 1;
        /* @fixme later @var Baz */
        return $z;
    }
}
/* @Todo mixed */
foreach ($a as $b) {}
"#
    );
}

#[test]
fn native_constant_invocation_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"fix_built_in": false}"#,
            NC1,
        ),
        r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo PHP_EOL, M_PI, PHP_VERSION, FOO, FOO, \Bar\BAZ, null, NULL, true, false, IMPORTED, E_ALL;
$a = [PHP_INT_MAX => MY_CONST, MY_CONST => 1];
function f($x = PHP_EOL, $y = CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . M_PI . Null . TRUE; }
const LOCAL = 1;
echo LOCAL, True;
"#
    );
}

#[test]
fn native_constant_invocation_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"fix_built_in": false}"#,
            NC2,
        ),
        r#"<?php
namespace A {
    echo PHP_EOL, FOO, M_PI, MY_CONST;
}
namespace {
    echo PHP_EOL, FOO, MY_CONST;
}
namespace B\C {
    echo PHP_VERSION, BAR, TRUE;
}
"#
    );
}

#[test]
fn native_constant_invocation_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"fix_built_in": false}"#,
            NC3,
        ),
        r#"<?php
echo PHP_EOL, FOO, null, MY_CONST, M_PI;
function g() { return [E_ALL, OTHER, false, TRUE]; }
"#
    );
}

#[test]
fn native_constant_invocation_4() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"fix_built_in": false, "include": ["MY_CONST", "FOO"]}"#,
            NC1,
        ),
        r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo PHP_EOL, M_PI, PHP_VERSION, \FOO, \FOO, \Bar\BAZ, null, NULL, true, false, IMPORTED, E_ALL;
$a = [PHP_INT_MAX => \MY_CONST, \MY_CONST => 1];
function f($x = PHP_EOL, $y = CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . M_PI . Null . TRUE; }
const LOCAL = 1;
echo LOCAL, True;
"#
    );
}

#[test]
fn native_constant_invocation_5() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"fix_built_in": false, "include": ["MY_CONST", "FOO"]}"#,
            NC2,
        ),
        r#"<?php
namespace A {
    echo PHP_EOL, \FOO, M_PI, \MY_CONST;
}
namespace {
    echo PHP_EOL, \FOO, \MY_CONST;
}
namespace B\C {
    echo PHP_VERSION, BAR, TRUE;
}
"#
    );
}

#[test]
fn native_constant_invocation_6() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"fix_built_in": false, "include": ["MY_CONST", "FOO"]}"#,
            NC3,
        ),
        r#"<?php
echo PHP_EOL, \FOO, null, \MY_CONST, M_PI;
function g() { return [E_ALL, OTHER, false, TRUE]; }
"#
    );
}

#[test]
fn native_constant_invocation_7() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"include": ["MY_CONST"]}"#,
            NC1,
        ),
        r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo \PHP_EOL, \M_PI, \PHP_VERSION, FOO, FOO, \Bar\BAZ, null, NULL, true, false, IMPORTED, \E_ALL;
$a = [\PHP_INT_MAX => \MY_CONST, \MY_CONST => 1];
function f($x = \PHP_EOL, $y = CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . \M_PI . Null . TRUE; }
const LOCAL = 1;
echo LOCAL, True;
"#
    );
}

#[test]
fn native_constant_invocation_8() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"include": ["MY_CONST"]}"#,
            NC2,
        ),
        r#"<?php
namespace A {
    echo \PHP_EOL, FOO, \M_PI, \MY_CONST;
}
namespace {
    echo \PHP_EOL, FOO, \MY_CONST;
}
namespace B\C {
    echo \PHP_VERSION, BAR, TRUE;
}
"#
    );
}

#[test]
fn native_constant_invocation_9() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"include": ["MY_CONST"]}"#,
            NC3,
        ),
        r#"<?php
echo \PHP_EOL, FOO, null, \MY_CONST, \M_PI;
function g() { return [\E_ALL, OTHER, false, TRUE]; }
"#
    );
}

#[test]
fn native_constant_invocation_10() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"exclude": ["PHP_EOL", "M_PI"]}"#,
            NC1,
        ),
        r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo PHP_EOL, M_PI, \PHP_VERSION, FOO, FOO, \Bar\BAZ, \null, \NULL, \true, \false, IMPORTED, \E_ALL;
$a = [\PHP_INT_MAX => MY_CONST, MY_CONST => 1];
function f($x = PHP_EOL, $y = CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . M_PI . \Null . \TRUE; }
const LOCAL = 1;
echo LOCAL, \True;
"#
    );
}

#[test]
fn native_constant_invocation_11() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"exclude": ["PHP_EOL", "M_PI"]}"#,
            NC2,
        ),
        r#"<?php
namespace A {
    echo PHP_EOL, FOO, M_PI, MY_CONST;
}
namespace {
    echo PHP_EOL, FOO, MY_CONST;
}
namespace B\C {
    echo \PHP_VERSION, BAR, \TRUE;
}
"#
    );
}

#[test]
fn native_constant_invocation_12() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"exclude": ["PHP_EOL", "M_PI"]}"#,
            NC3,
        ),
        r#"<?php
echo PHP_EOL, FOO, \null, MY_CONST, M_PI;
function g() { return [\E_ALL, OTHER, \false, \TRUE]; }
"#
    );
}

#[test]
fn native_constant_invocation_13() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"exclude": []}"#,
            NC1,
        ),
        r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo \PHP_EOL, \M_PI, \PHP_VERSION, FOO, FOO, \Bar\BAZ, \null, \NULL, \true, \false, IMPORTED, \E_ALL;
$a = [\PHP_INT_MAX => MY_CONST, MY_CONST => 1];
function f($x = \PHP_EOL, $y = CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . \M_PI . \Null . \TRUE; }
const LOCAL = 1;
echo LOCAL, \True;
"#
    );
}

#[test]
fn native_constant_invocation_14() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"exclude": []}"#,
            NC2,
        ),
        r#"<?php
namespace A {
    echo \PHP_EOL, FOO, \M_PI, MY_CONST;
}
namespace {
    echo \PHP_EOL, FOO, MY_CONST;
}
namespace B\C {
    echo \PHP_VERSION, BAR, \TRUE;
}
"#
    );
}

#[test]
fn native_constant_invocation_15() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"exclude": []}"#,
            NC3,
        ),
        r#"<?php
echo \PHP_EOL, FOO, \null, MY_CONST, \M_PI;
function g() { return [\E_ALL, OTHER, \false, \TRUE]; }
"#
    );
}

#[test]
fn native_constant_invocation_16() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"exclude": ["null"]}"#,
            NC1,
        ),
        r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo \PHP_EOL, \M_PI, \PHP_VERSION, FOO, FOO, \Bar\BAZ, null, NULL, \true, \false, IMPORTED, \E_ALL;
$a = [\PHP_INT_MAX => MY_CONST, MY_CONST => 1];
function f($x = \PHP_EOL, $y = CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . \M_PI . Null . \TRUE; }
const LOCAL = 1;
echo LOCAL, \True;
"#
    );
}

#[test]
fn native_constant_invocation_17() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"exclude": ["null"]}"#,
            NC2,
        ),
        r#"<?php
namespace A {
    echo \PHP_EOL, FOO, \M_PI, MY_CONST;
}
namespace {
    echo \PHP_EOL, FOO, MY_CONST;
}
namespace B\C {
    echo \PHP_VERSION, BAR, \TRUE;
}
"#
    );
}

#[test]
fn native_constant_invocation_18() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"exclude": ["null"]}"#,
            NC3,
        ),
        r#"<?php
echo \PHP_EOL, FOO, null, MY_CONST, \M_PI;
function g() { return [\E_ALL, OTHER, \false, \TRUE]; }
"#
    );
}

#[test]
fn native_constant_invocation_19() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"exclude": ["NULL", "True"]}"#,
            NC1,
        ),
        r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo \PHP_EOL, \M_PI, \PHP_VERSION, FOO, FOO, \Bar\BAZ, null, NULL, true, \false, IMPORTED, \E_ALL;
$a = [\PHP_INT_MAX => MY_CONST, MY_CONST => 1];
function f($x = \PHP_EOL, $y = CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . \M_PI . Null . TRUE; }
const LOCAL = 1;
echo LOCAL, True;
"#
    );
}

#[test]
fn native_constant_invocation_20() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"exclude": ["NULL", "True"]}"#,
            NC3,
        ),
        r#"<?php
echo \PHP_EOL, FOO, null, MY_CONST, \M_PI;
function g() { return [\E_ALL, OTHER, \false, TRUE]; }
"#
    );
}

#[test]
fn native_constant_invocation_21() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"strict": false}"#,
            NC1,
        ),
        r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo \PHP_EOL, \M_PI, \PHP_VERSION, FOO, \FOO, \Bar\BAZ, null, NULL, true, \false, IMPORTED, \E_ALL;
$a = [\PHP_INT_MAX => MY_CONST, \MY_CONST => 1];
function f($x = \PHP_EOL, $y = \CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . \M_PI . Null . TRUE; }
const LOCAL = 1;
echo LOCAL, True;
"#
    );
}

#[test]
fn native_constant_invocation_22() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"strict": false}"#,
            NC2,
        ),
        r#"<?php
namespace A {
    echo \PHP_EOL, \FOO, \M_PI, MY_CONST;
}
namespace {
    echo \PHP_EOL, \FOO, MY_CONST;
}
namespace B\C {
    echo \PHP_VERSION, \BAR, TRUE;
}
"#
    );
}

#[test]
fn native_constant_invocation_23() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"strict": false}"#,
            NC3,
        ),
        r#"<?php
echo \PHP_EOL, \FOO, null, MY_CONST, \M_PI;
function g() { return [\E_ALL, \OTHER, false, TRUE]; }
"#
    );
}

#[test]
fn native_constant_invocation_24() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"scope": "namespaced"}"#,
            NC2,
        ),
        r#"<?php
namespace A {
    echo \PHP_EOL, FOO, \M_PI, MY_CONST;
}
namespace {
    echo PHP_EOL, \FOO, MY_CONST;
}
namespace B\C {
    echo \PHP_VERSION, BAR, TRUE;
}
"#
    );
}

#[test]
fn native_constant_invocation_25() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"scope": "namespaced"}"#,
            NC3,
        ),
        r#"<?php
echo PHP_EOL, \FOO, null, MY_CONST, \M_PI;
function g() { return [E_ALL, \OTHER, false, TRUE]; }
"#
    );
}

#[test]
fn native_constant_invocation_26() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"scope": "namespaced", "strict": false, "include": ["MY_CONST"], "exclude": ["E_ALL"]}"#,
            NC1,
        ),
        r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo \PHP_EOL, \M_PI, \PHP_VERSION, FOO, \FOO, \Bar\BAZ, \null, \NULL, \true, \false, IMPORTED, E_ALL;
$a = [\PHP_INT_MAX => \MY_CONST, \MY_CONST => 1];
function f($x = \PHP_EOL, $y = \CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . \M_PI . \Null . \TRUE; }
const LOCAL = 1;
echo LOCAL, \True;
"#
    );
}

#[test]
fn native_constant_invocation_27() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"scope": "namespaced", "strict": false, "include": ["MY_CONST"], "exclude": ["E_ALL"]}"#,
            NC2,
        ),
        r#"<?php
namespace A {
    echo \PHP_EOL, \FOO, \M_PI, \MY_CONST;
}
namespace {
    echo PHP_EOL, \FOO, MY_CONST;
}
namespace B\C {
    echo \PHP_VERSION, \BAR, \TRUE;
}
"#
    );
}

#[test]
fn native_constant_invocation_28() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"scope": "namespaced", "strict": false, "include": ["MY_CONST"], "exclude": ["E_ALL"]}"#,
            NC3,
        ),
        r#"<?php
echo PHP_EOL, \FOO, null, MY_CONST, \M_PI;
function g() { return [E_ALL, \OTHER, false, TRUE]; }
"#
    );
}

#[test]
fn native_constant_invocation_29() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"include": ["null", "TRUE"], "fix_built_in": false, "exclude": []}"#,
            NC1,
        ),
        r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo PHP_EOL, M_PI, PHP_VERSION, FOO, FOO, \Bar\BAZ, \null, \NULL, \true, false, IMPORTED, E_ALL;
$a = [PHP_INT_MAX => MY_CONST, MY_CONST => 1];
function f($x = PHP_EOL, $y = CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . M_PI . \Null . \TRUE; }
const LOCAL = 1;
echo LOCAL, \True;
"#
    );
}

#[test]
fn native_constant_invocation_30() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"include": ["null", "TRUE"], "fix_built_in": false, "exclude": []}"#,
            NC2,
        ),
        r#"<?php
namespace A {
    echo PHP_EOL, FOO, M_PI, MY_CONST;
}
namespace {
    echo PHP_EOL, FOO, MY_CONST;
}
namespace B\C {
    echo PHP_VERSION, BAR, \TRUE;
}
"#
    );
}

#[test]
fn native_constant_invocation_31() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"include": ["null", "TRUE"], "fix_built_in": false, "exclude": []}"#,
            NC3,
        ),
        r#"<?php
echo PHP_EOL, FOO, \null, MY_CONST, M_PI;
function g() { return [E_ALL, OTHER, false, \TRUE]; }
"#
    );
}

#[test]
fn native_constant_invocation_32() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"include": ["Null"], "fix_built_in": false}"#,
            NC1,
        ),
        r#"<?php
namespace App;

use const Vendor\IMPORTED;

echo PHP_EOL, M_PI, PHP_VERSION, FOO, FOO, \Bar\BAZ, null, NULL, true, false, IMPORTED, E_ALL;
$a = [PHP_INT_MAX => MY_CONST, MY_CONST => 1];
function f($x = PHP_EOL, $y = CUSTOM) { return Foo::PHP_EOL . $x->PHP_EOL . M_PI . Null . TRUE; }
const LOCAL = 1;
echo LOCAL, True;
"#
    );
}

#[test]
fn native_constant_invocation_33() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"include": ["Null"], "fix_built_in": false}"#,
            NC2,
        ),
        r#"<?php
namespace A {
    echo PHP_EOL, FOO, M_PI, MY_CONST;
}
namespace {
    echo PHP_EOL, FOO, MY_CONST;
}
namespace B\C {
    echo PHP_VERSION, BAR, TRUE;
}
"#
    );
}

#[test]
fn native_constant_invocation_34() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ConstantNotation\NativeConstantInvocationFixer"#,
            r#"{"include": ["Null"], "fix_built_in": false}"#,
            NC3,
        ),
        r#"<?php
echo PHP_EOL, FOO, null, MY_CONST, M_PI;
function g() { return [E_ALL, OTHER, false, TRUE]; }
"#
    );
}

#[test]
fn control_structure_continuation_position_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\ControlStructureContinuationPositionFixer"#,
            r#"{"position": "next_line"}"#,
            CN1,
        ),
        r#"<?php
if ($a) {
    b();
}
else {
    c();
}
if ($a) {
    b();
}
elseif ($c) {
    d();
}
else {
    e();
}
try {
    f();
}
catch (E $e) {
}
finally {
}
try {
    f();
}
catch (E $e) {
}
finally {
}
do {
    g();
}
while ($x);
do {
    g();
}
while ($x);
    if ($a) {
        h();
    }
    else if ($b) { i(); }
    else { j(); }
while ($y) {
}
while ($z) {}
if ($a) {
} // comment
else {
}
"#
    );
}

#[test]
fn empty_loop_body_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\EmptyLoopBodyFixer"#,
            r#"{"style": "braces"}"#,
            LB1,
        ),
        r#"<?php
while (foo()) {}
while (foo()){}
for ($i = 0; $i < 3; ++$i) {
}
for (;;){}
foreach ($a as $b) {

}
foreach ($a as $b){}
while ($x) { /* c */ }
do { x(); } while ($y);
do {} while ($y);
while ($z) {}
$o->while($a);
while (a()) // c
{}
"#
    );
}

#[test]
fn empty_loop_condition_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\EmptyLoopConditionFixer"#,
            r#"{"style": "for"}"#,
            LC1,
        ),
        r#"<?php
for (;;) { a(); }
  for(;;){ b(); }
for(;;) { c(); }  
for ( ; ; ) { d(); }
    for(;;){ e(); }
while (TRUE) { f(); }
while (1) { g(); }
do { h(); } while ($x);
for (/* c */;;) { i(); }
  for(;;)/* c */ { j(); }
for ($i = 0;;) {}
"#
    );
}

#[test]
fn no_alternative_syntax_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoAlternativeSyntaxFixer"#,
            r#"{"fix_non_monolithic_code": false}"#,
            NA1,
        ),
        r#"<?php if ($a): ?>
<p>one</p>
<?php elseif ($b): ?>
<p>two</p>
<?php else: ?>
<p>three</p>
<?php endif; ?>
<?php foreach ($x as $y): echo $y; endforeach; ?>
"#
    );
}

#[test]
fn no_break_comment_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoBreakCommentFixer"#,
            r#"{"comment_text": "fall through"}"#,
            NB1,
        ),
        r#"<?php
switch ($a) {
    case 1:
        foo();
        // fall through
    case 2:
        bar();
        // no break
        // fall through
    case 3:
        baz();
        // fall through
    case 4:
        qux();
        break;
    case 5:
        // FALL THROUGH
        x();
        /* fall through intentionally */
    case 6:
        y();
        // no break
        // fall through
    default:
        z();
}
switch ($b) {
    case 1:
        a();

        // fall through
    case 2:
    case 3:
        return;
    case 4:
        throw new E();
}
"#
    );
}

#[test]
fn no_break_comment_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoBreakCommentFixer"#,
            r#"{"comment_text": "FALL through"}"#,
            NB1,
        ),
        r#"<?php
switch ($a) {
    case 1:
        foo();
        // FALL through
    case 2:
        bar();
        // no break
        // FALL through
    case 3:
        baz();
        // fall through
    case 4:
        qux();
        break;
    case 5:
        // FALL THROUGH
        x();
        /* fall through intentionally */
    case 6:
        y();
        // no break
        // FALL through
    default:
        z();
}
switch ($b) {
    case 1:
        a();

        // FALL through
    case 2:
    case 3:
        return;
    case 4:
        throw new E();
}
"#
    );
}

#[test]
fn no_break_comment_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoBreakCommentFixer"#,
            r#"{"comment_text": "some text (x)"}"#,
            NB1,
        ),
        r#"<?php
switch ($a) {
    case 1:
        foo();
        // some text (x)
    case 2:
        bar();
        // no break
        // some text (x)
    case 3:
        baz();
        // fall through
        // some text (x)
    case 4:
        qux();
        break;
    case 5:
        // FALL THROUGH
        x();
        /* fall through intentionally */
        // some text (x)
    case 6:
        y();
        // no break
        // some text (x)
    default:
        z();
        # Fall Through
}
switch ($b) {
    case 1:
        a();

        // some text (x)
    case 2:
    case 3:
        return;
        // fall through
    case 4:
        throw new E();
}
"#
    );
}

#[test]
fn no_unneeded_braces_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededBracesFixer"#,
            r#"{"namespaces": true}"#,
            UB1,
        ),
        r#"<?php
namespace Foo;
    use A\B;
    
        echo 1;
    
    function f() {  return 1;  }

"#
    );
}

#[test]
fn no_unneeded_braces_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededBracesFixer"#,
            r#"{"namespaces": true}"#,
            UB4,
        ),
        r#"<?php
// c
namespace Foo // why
;
    class A {}

"#
    );
}

#[test]
fn doctrine_annotation_array_assignment_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationArrayAssignmentFixer"#,
            r#"{"operator": ":"}"#,
            DA1,
        ),
        r#"<?php
/**
 * @Foo({bar : "baz", "x" : 1, y: {z : 2, w : 3}})
 * @Bar(a = 1, b = {c: 2})
 * @author me {a : 1}
 * @Custom({a : 1})
 * @param {a : 1}
 */
class A
{
    /**
     * @ORM\Column(options={"default" : 0, "x" : 1})
     * @custom({k : 1})
     */
    public $x;
}
"#
    );
}

#[test]
fn doctrine_annotation_array_assignment_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationArrayAssignmentFixer"#,
            r#"{"ignored_tags": ["Foo", "custom"]}"#,
            DA1,
        ),
        r#"<?php
/**
 * @Foo({bar : "baz", "x" = 1, y: {z : 2, w = 3}})
 * @Bar(a = 1, b = {c= 2})
 * @author me {a : 1}
 * @Custom({a = 1})
 * @param {a : 1}
 */
class A
{
    /**
     * @ORM\Column(options={"default" = 0, "x" = 1})
     * @custom({k : 1})
     */
    public $x;
}
"#
    );
}

#[test]
fn doctrine_annotation_array_assignment_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\DoctrineAnnotation\DoctrineAnnotationArrayAssignmentFixer"#,
            r#"{"ignored_tags": [], "operator": ":"}"#,
            DA1,
        ),
        r#"<?php
/**
 * @Foo({bar : "baz", "x" : 1, y: {z : 2, w : 3}})
 * @Bar(a = 1, b = {c: 2})
 * @author me {a : 1}
 * @Custom({a : 1})
 * @param {a : 1}
 */
class A
{
    /**
     * @ORM\Column(options={"default" : 0, "x" : 1})
     * @custom({k : 1})
     */
    public $x;
}
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_1() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["break"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break 1; }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return ($a);
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return ($a) + 1;
}
function h() { return ($a and $b); }
die();
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_2() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["clone"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone $a;
    $p = clone $a->b;
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return ($a);
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return ($a) + 1;
}
function h() { return ($a and $b); }
die();
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_3() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["continue"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue 1;
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return ($a);
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return ($a) + 1;
}
function h() { return ($a and $b); }
die();
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_4() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["echo_print"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo "x";
    print "y";
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return ($a);
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return ($a) + 1;
}
function h() { return ($a and $b); }
die();
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_5() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["return"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return $a;
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return $a + 1;
}
function h() { return $a and $b; }
die();
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_6() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["switch_case"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case 1:
            break;
        case $b :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return ($a);
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return ($a) + 1;
}
function h() { return ($a and $b); }
die();
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_7() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["yield"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return ($a);
}
function g() {
    yield $a;
    yield from ($b);
    $x = yield $c;
    return ($a) + 1;
}
function h() { return ($a and $b); }
die();
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_8() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["yield_from"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return ($a);
}
function g() {
    yield ($a);
    yield from $b;
    $x = yield ($c);
    return ($a) + 1;
}
function h() { return ($a and $b); }
die();
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_9() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["others"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = $a instanceof Foo;
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo($a, $b);
    $g = [$a, $b + 1];
    $h = $a + $b;
    $i = (new Foo())->bar();
    $j = $a->b;
    $k = (int) $a;
    $l = -$a;
    $m = ($a + $b) * 2;
    $n = fn () => $a;
    for ($i = 0; $i < 1; $i++) {}
    exit;
    $q = $a ? ($b) : ($x);
    $r = $a;
    $s = "a" . 'b';
    $t = $a[$b];
    require ("x.php");
    return ($a);
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return ($a) + 1;
}
function h() { return ($a and $b); }
die;
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_10() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["negative_instanceof"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !$a instanceof Foo;
    if (!$a instanceof Foo) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return ($a);
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return ($a) + 1;
}
function h() { return ($a and $b); }
die();
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_11() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": []}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return ($a);
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return ($a) + 1;
}
function h() { return ($a and $b); }
die();
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_12() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["break", "clone", "continue", "echo_print", "return", "switch_case", "yield", "yield_from", "others", "negative_instanceof"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break 1; }
        continue 1;
    }
    $o = clone $a;
    $p = clone $a->b;
    echo "x";
    print "y";
    echo ($a), ($b);
    switch ($a) {
        case 1:
            break;
        case $b :
            break;
    }
    $c = $a instanceof Foo;
    $d = !$a instanceof Foo;
    if (!$a instanceof Foo) {}
    $e = foo($a, $b);
    $g = [$a, $b + 1];
    $h = $a + $b;
    $i = (new Foo())->bar();
    $j = $a->b;
    $k = (int) $a;
    $l = -$a;
    $m = ($a + $b) * 2;
    $n = fn () => $a;
    for ($i = 0; $i < 1; $i++) {}
    exit;
    $q = $a ? ($b) : ($x);
    $r = $a;
    $s = "a" . 'b';
    $t = $a[$b];
    require ("x.php");
    return $a;
}
function g() {
    yield $a;
    yield from $b;
    $x = yield $c;
    return $a + 1;
}
function h() { return $a and $b; }
die;
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_13() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["others", "negative_instanceof"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = $a instanceof Foo;
    $d = !$a instanceof Foo;
    if (!$a instanceof Foo) {}
    $e = foo($a, $b);
    $g = [$a, $b + 1];
    $h = $a + $b;
    $i = (new Foo())->bar();
    $j = $a->b;
    $k = (int) $a;
    $l = -$a;
    $m = ($a + $b) * 2;
    $n = fn () => $a;
    for ($i = 0; $i < 1; $i++) {}
    exit;
    $q = $a ? ($b) : ($x);
    $r = $a;
    $s = "a" . 'b';
    $t = $a[$b];
    require ("x.php");
    return ($a);
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return ($a) + 1;
}
function h() { return ($a and $b); }
die;
"#
    );
}

#[test]
fn no_unneeded_control_parentheses_14() {
    assert_eq!(
        fix(
            r#"PhpCsFixer\Fixer\ControlStructure\NoUnneededControlParenthesesFixer"#,
            r#"{"statements": ["return", 1, "bogus"]}"#,
            CP1B,
        ),
        r#"<?php
function f($a, $b, $x) {
    foreach ($x as $y) {
        if ($y) { break (1); }
        continue (1);
    }
    $o = clone ($a);
    $p = clone($a->b);
    echo ("x");
    print ("y");
    echo ($a), ($b);
    switch ($a) {
        case (1):
            break;
        case ($b) :
            break;
    }
    $c = ($a instanceof Foo);
    $d = !($a instanceof Foo);
    if (!($a instanceof Foo)) {}
    $e = foo(($a), ($b));
    $g = [($a), ($b) + 1];
    $h = ($a) + ($b);
    $i = (new Foo())->bar();
    $j = ($a)->b;
    $k = (int) ($a);
    $l = -($a);
    $m = ($a + $b) * 2;
    $n = fn () => ($a);
    for (($i = 0); $i < 1; ($i++)) {}
    exit();
    $q = $a ? ($b) : ($x);
    $r = (($a));
    $s = ("a") . ('b');
    $t = $a[($b)];
    require ("x.php");
    return $a;
}
function g() {
    yield ($a);
    yield from ($b);
    $x = yield ($c);
    return $a + 1;
}
function h() { return $a and $b; }
die();
"#
    );
}
