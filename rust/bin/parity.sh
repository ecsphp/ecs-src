#!/usr/bin/env bash
# Fixes copies of the given directories with blink and with ecs-rust, using the
# same rules, and fails on any byte difference. The rules that undo another one
# run in a second round, and the errors of those that only report are compared in a
# third. With --mutate, the copies first
# get uppercased keywords and constants, stray whitespace and extra EOF
# newlines, so every ported rule has work to do. Files where that leaves invalid
# PHP may differ. With --shard 2/3, only every third file is compared, from the
# second one on, so CI can split the files between jobs.
#
#   rust/bin/parity.sh [--mutate] [--shard <n>/<total>] <dir>...
set -euo pipefail
# the mutations depend on the order of the files
export LC_ALL=C

root="$(cd "$(dirname "$0")/../.." && pwd)"
mutate=0
if [ "${1:-}" = "--mutate" ]; then
    mutate=1
    shift
fi
shard=""
if [ "${1:-}" = "--shard" ]; then
    shard="${2:-}"
    [[ "$shard" =~ ^[1-9][0-9]*/[1-9][0-9]*$ ]] && [ "${shard%/*}" -le "${shard#*/}" ] || { echo "invalid shard: $shard" >&2; exit 2; }
    shift 2
fi
[ $# -gt 0 ] || { echo "usage: $0 [--mutate] [--shard <n>/<total>] <dir>..." >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

if [ -n "${BLINK_BIN:-}" ]; then
    cp "$BLINK_BIN" "$work/blink"
else
    (cd "$root/blink" && go build -o "$work/blink" .)
fi
# CI passes a binary built once for all jobs
rust="${ECS_RUST_BIN:-}"
if [ -z "$rust" ]; then
    (cd "$root/rust" && cargo build --release --quiet)
    rust="$root/rust/target/release/ecs-rust"
fi

mkdir -p "$work/src"
for dir in "$@"; do
    mkdir -p "$work/src/$(basename "$dir")"
    cp -r "$dir/." "$work/src/$(basename "$dir")/"
done

if [ "$mutate" = 1 ]; then
    find "$work/src" -name '*.php' -print0 | sort -z | xargs -0 -P"$(nproc)" -n200 perl -0777 -pi -e '
        s/^((?:abstract |final )?class (\w+)[^{;]*?(?:extends (\S+)[^{;]*)?\{)/$1 . ($3 ? " function $2(\$a) { \$this->__construct(\$a); }\n function zed_foo() { parent::$3(); }" : " function $2(\$a) { foo(\$a); }")/gme unless /\bnamespace\b/i;
        # in a class within an if, the next step would put statements between methods
        s/^\s+\}\K$/ /gm if /^    (?:abstract |final )?class \w/m'
    find "$work/src" -name '*.php' -print0 | sort -z | xargs -0 -P"$(nproc)" -n200 perl -pi -e '
        s/^\}$/}\n\/**\n * \@group a b\n * \@covers \\Foo\\BarTrait\n * \@covers \\Foo\\Bar::baz\n * \@covers ::foo\n * \@uses Foo\n * \@requires PHP >= 8.1\n * \@backupGlobals enabled\n * \@small\n *\/\nfinal class Qux$.Test extends TestCase {\n\/** \@test *\/\npublic function itWorks() {\n    \$this->assertTrue(is_null(\$a), \x27x\x27); \$this->assertFalse( \\file_exists( \$a ) ); self::assertTrue(is_array(\$a)); static::assertFalse(\\is_int(\$a, ));\n    \$this->assertTrue(\$a instanceof Foo); \$this->assertFalse(! \$a instanceof \\Foo\\Bar, \$b); \$this->assertTrue(str_contains(\$a, \x27b\x27)); \$this->assertSame(1, count(\$a)); \$this->assertNotEquals(\$a, \\sizeof( \$b ), \x27x\x27);\n    \$x = function () { \$this->assertTrue(empty(\$a)); }; \$this->assertThat(\$a, \$this->once()); \$this->fail(...);\n}\n\/**\n * Some text\n *\n * \@expectedException Foo\n * \@expectedExceptionMessage It\x27s\n *   long\n * \@expectedExceptionCode 12\n *\/\npublic function testB() {\n    foo();\n}\n\/**\n * \@expectedException \\Foo\\Bar\n * \@expectedExceptionMessageRegExp \/a\/\n *\/\nprotected function testC() { }\n\/**\n * \@test\n * \@depends itWorks\n * \@depends clone Foo::bar\n * \@requires extension foo 8.1\n * \@testWith [1, "a"]\n *           [2, "b"]\n * \@dataProvider Foo::bar()\n * \@group c\n *\/\n#[Foo]\npublic function zedOther() {\n    \$this->setExpectedException(A::class, \x27b\x27, 5);\n    \$this->setExpectedException( A::class, null, );\n    \$this->setExpectedExceptionRegExp(\n        A::class,\n        \x27\/a\/\x27,\n        5\n    );\n    \$this->expectExceptionMessageRegExp(\x27\/a\/\x27);\n}\n\/\/ \@var int a\n\/\/ and more\npublic \$a;\n\/* \@see foo *\/\npublic \$b;\n# \@phpstan-ignore foo\nconst C = 1;\n}\n/ if $. % 4 == 3;
        s/^\}$/}\n\/**\n * \@Foo (a : 1 ,b = {c=1,d : "x"  ,},\n *  \@Bar())\n * \@covers B\n * \@covers a\n *\/\nclass ZedTest extends TestCase implements Zed, \\Abc {\n\/** \@var int *\/\npublic \$b;\nconst A = 1;\n\n\n\/** \@dataProvider two_b *\/\npublic function test_a(\$a) { return null; }\nfunction three() {}\npublic static function two_b() { return [1234567, 0xABCDEF12]; }\n#[B, A, Foo(1)] #[A]\npublic function __construct(private int \$a, public ?string \$c = null) {}\npublic function setUp(): void { \$x = function (\$y) use (\$z, &\$w, \$v) { return \$v; }; }\nuse Foo;\n\n\/** \@depends test_a *\/\npublic function test_c() {}\n}\n/ if $. % 4 == 1;
        s/^(\s+)break;$/$1 . ("\/\/ no break", "\/* No break: why *\/", "foo(); # no break here", "if (\$a) { throw new Foo; }", "throw new Foo;", "")[$. % 6]/e if $. % 4 != 0;
        s/^(\s+)(return\b.*;)$/$1\/\/ no break\n$1$2/ if $. % 7 == 2;
        s/^(\s*(?:public|protected|private)(?: static)? \$\w+);$/$1 = null, \$z$. = \\NULL;/ if $. % 4 == 1;
        s/^(\s{8,})\}$/$1\}\n$1\/** Just text. *\/\n$1\$a = \$b .\n$1  "\\d\\\\w\\n" . 1 . 2.5 ?\n$1 foo() :\n$1 bar(\$a &&\n$1\$b);\n$1throw new Foo(\n$1  \$a, \/\/ why\n$1  1\n$1);/ if $. % 43 == 2;
        s/^(\s*)\* \@(param|return|var) (\S+)(.*)$/$1* \@$2 $3|null|Foo<B|a, array{x: int|null}>$4 The text./ if $. % 7 == 3;
        s/^(\s*)\* \@param (\S+) (\$\w+)(.*)$/$1* \@param $2   $3  $4\n$1*   more text\n$1* \@method static int foo(int|null \$a)  Bar/ if $. % 11 == 3;
        s/ (&&|\|\||\?\?|=>|=) /$1\n /g if $. % 17 == 5 && !m{//|#|\*};
        s/^\}$/}\n?>\n<?= 1 ?>\n<?php/ if $. % 5 == 0;
        s/^(\s{8,})\}$/$1\}\n$1while (next(\$a)) { }\n$1for (;;) { break; }\n$1do { \$i++; } while (true);\n$1\$b = `ls \$a`;/ if $. % 31 == 0;
        s/^(\s{8,})\}$/$1\}\n$1if (\$a) { return 1; } else { foo(1, ); }\n$1if (\$a) { return 1; } elseif (\$b) echo 2;/ if $. % 37 == 0;
        s/^(\s{8,})\}$/$1\}\n$1switch (\$a) { case 1 : break; default : }\n$1\$b = "\${a} $\${a}";/ if $. % 41 == 0;
        s/^(\s*)\* \@(return|throws)(.*)$/$1* \@$2$3\n$1* \@param int \$x/ if $. % 3 == 0;
        s/^(\s*)\* \@(deprecated|internal|see)(.*)$/$1* {\@$2$3}/ if $. % 2 == 1;
        s/^(\s*)\/\*\*$/$1\/**\n$1 * {\@inheritdoc}\n$1 * \@covers Foo/ if $. % 5 == 0;
        s/^(\s{8,})\}$/$1\}\n$1array_push(\$a->b, [1, 2]);\n$1\\array_push( \$a , \$b );\n$1\$a = strpos(\$b, \x27x\x27) === 0;\n$1\$a = false !== \\strpos(\$b, \$c);\n$1\$a = strpos(\$a, \x27x\x27) !== 0 && 0 === strpos("a", \$b);\n$1\$a = sizeof(\$b) + count(join(\x27,\x27, \$b));\n$1\$a = pow(\$a, 2) + \\pow( \$a + 1, pow(\$b, -1) );\n$1\$a = rand() + rand(1, 2) + getrandmax();\n$1settype(\$a, \x27int\x27);\n$1settype( \$a , "null" );/ if $. % 11 == 1;
        s/^(\s{8,})\}$/$1\}\n$1\$a = intval(\$b) + floatval(\$b->c[\x27d\x27]);\n$1\$a = strval( \$b . \x27x\x27 )[0];\n$1\$a = boolval(intval(\$b));\n$1\$a = new DateTime(\x27now\x27);\n$1\$a = \\date_create();\n$1\$a = dirname(dirname(dirname(\$b), 2));\n$1\$a = \\DateTime::createFromFormat(\x27Y-m-d\x27, \$b);\n$1\$a = fopen(\$b, \x27br+\x27);\n$1\$a = fopen(\$b, \x27rt\x27);\n$1\$a = implode(\$b) . implode(\$b, \x27, \x27);\n$1\$a = sprintf(\x27foo\x27) . \\sprintf( \x27x\x27 );\n$1printf(\x27foo\x27);/ if $. % 11 == 7;
        s/^(\s{8,})\}$/$1\}\n$1call_user_func(\x27foo\x27, 1);\n$1call_user_func_array(\$a, [1]);\n$1call_user_func(\$a->b, \$c);\n$1\\call_user_func(function (\$x) { return \$x; }, 1);\n$1\$a = array_map(fn (\$x) => \$x + 1, \$b);\n$1\$a = dirname(__FILE__) . \\dirname( __FILE__ , );\n$1trigger_error(\x27foo\x27, E_USER_DEPRECATED);\n$1\\trigger_error( \x27foo\x27, E_USER_DEPRECATED );\n$1\$a = pi() . phpversion() . \\php_sapi_name();\n$1\$a = get_class(\$this) . get_class() . get_called_class() . get_class(\$b) . \\get_class( \$b );/ if $. % 11 == 9;
        s/^(\s{8,})\}$/$1\}\n$1\$a = is_null(\$b) || !is_null(\$b[0]) || \\is_null( \$a = \$b );\n$1\$a = (int) is_null(\$b) + 1 && is_null(\$a ?? \$b) == \$c;\n$1\$a = \$b and \$c or \$d;\n$1\$a = \$a + 1;\n$1\$a->b = \$a->b . \x27x\x27;\n$1\$a[\x27b\x27] = \$a[\x27b\x27] * \$c;\n$1\$a = \$b ? \$b : 1;\n$1foo(\$a->b() ? \$a->b() : null, (\$b[\x27c\x27]) ? \$b[\x27c\x27] : 2);\n$1\$a = in_array(\$b, \$c) && array_search(\$b, \$c, );\n$1\$a = base64_decode(\$b) . mb_detect_encoding(\$b) . strlen(\$a) . substr(\$a, 1);\n$1\$a = \$b == \$c || \$b != \$d;/ if $. % 11 == 5;
        s/^(\s{8,})\}$/$1\}\n$1echo(\$a); echo (\x27a\x27) ; echo(\$a + 1); echo (\$a) . (\$b);\n$1\$a = \$b === 1 ? true : false;\n$1\$a = foo(\$b > 1 && ! \$c ? FALSE : TRUE, \$b < 2 ? false : true);\n$1\$a = [\$b . \$c == \$d ? false : true];\n$1\$a = (boolean) \$b . (INTEGER) \$c . (double)\$d . (binary) \$e . (String) (Int) \$f;\n$1\$a = include(\$b); include_once (\$c);\n$1\$a = array_map(function (\$x) use (\$y) { return function () use (\$x) { return \$x; }; }, \$b);\n$1foreach ( \$a  AS \$k=>\$v ) { foo(); }/ if $. % 11 == 4;
        s/^(\s{8,})\}$/$1\}\n$1\$a = <<<EOT\n    foo\n            bar\n\t  baz\nEOT;/ if $. % 11 == 2;
        s/^(\s{8,})\}$/$1\}\n$1if (\$a === 1) { return true; } return false;/ if $. % 11 == 6;
        s/^(\s{8,})\}$/$1\}\n$1if (\$a === 1 || ! \$b) {\n$1    return false;\n$1} else {\n$1    return true;\n$1}/ if $. % 11 == 8;
        s/^(\s{8,})\}$/$1\}\n$1try { foo(); } catch (\\Exception | \\LogicException \$zed) { } catch (\\TypeError \$zed) { }\n$1try { foo(); } catch (\\Exception \$zed) { } catch (\\Throwable \$zed) { }/ if $. % 11 == 10;
        s/^(\s{8,})\}$/$1\}\n$1\$a = strlen(\$b) === 0 || 0 < \\strlen( \$b->c ) || strlen(\$a . \$b) >= 1 || 1 > strlen((string) \$c);\n$1\$a = 0755 + 00_17;\n$1\$a = clone (\$b);\n$1print (\$a);\n$1echo (\$a) . 1;\n$1\$a = [clone (\$b->c), print (\$a)];\n$1\$a = "\$b[c] \$b->d {\$b}\$c";\n$1\$a = (new Foo(\$b))->bar() == 1;\n$1\$a = function (\$x) { \$y = foo(\$x); return \$y; };/ if $. % 11 == 3;
        s/^(namespace [\w\\]+;)$/$1\n\/** \@internal *\/ class A$. { use Zed, \\Foo\\Bar; use Alpha { foo as bar; } protected \$a; private function b() { return 1; } final private function c(): int { return \$this->b(); } function __toString() { return A$.::class; } function d(A$. \$a, \$b = 1, ?int \$c = null, int \$d = null, \$e): A$. { return new A$.; } }\n\/**\n * \@readonly\n *\/\nfinal class B$. extends A$. { protected ?int \$a; final public function b(): iterable { return [1, \x27a\x27 => [2, 3],]; } function __sleep() { return []; } function __wakeup() { \$this->a = "x  \n  \$b y\t\n"; } final protected function c() { yield from [1, 2]; yield from array(\$a => 3, 4,); } }\nabstract class C$. { public function a() { unset(\$this->a, \$b, \$c->d); unset(self::\$a); return function (\$x) use (\$y) { return \$x + \$y; }; } public static function b(\$a, &\$b, ...\$c) { return static function () { return; }; } }\nfinal class D$. { protected ?int \$a = null; protected const PROTECTED = 1; protected function b() { return \x27a\\\x27  \n\\\\ b\x27 . "c \\" \n d"; } }/ if $. % 2 == 1;
        s/^(namespace [\w\\]+;)$/$1\nclass Foo$.Test extends TestCase {\npublic function setUp(): void { \$this->assertEquals(true, \$a); \$this->assertSame( null, \$b); self::assertNotSame(FALSE , \$c); static::assertNotEquals(\$a, \$b, \x27x\x27); }\nfunction tearDown() { \$this->assertInternalType(\x27array\x27, \$a); \$this->assertNotInternalType("null", \$a); \$this->assertFileNotExists(\$a); \$this->assertRegExp(\x27a\x27, \$b); }\n\/**\n     * \@dataProvider fooData\n     *\/\npublic function testFoo(\$a) { \$m = \$this->getMock(\x27A\x27); \$m = \$this->getMock(\x27A\x27, []); \$m->expects(\$this->once())->method(\x27a\x27)->will(\$this->returnValue(1)); \$m->will( \$this->returnCallback(fn () => 1, ) ); }\npublic function fooData() { return [[1]]; }\n#[DataProvider(\x27barData\x27)] function test_bar(\$a) { if (\$a instanceof PHPUnit_Framework_TestCase) { throw new \\PHPUnit_Framework_Error; } }\nprivate function barData(): array { return [[\$this->a]]; }\n}/ if $. % 2 == 0;
        s/^\}$/}\n\$a = 1;\nenum Suit$. :string { case A = \x27a\x27;\n\n\ncase B = \x27b\x27;\n\/** b *\/\ncase C = \x27c\x27; const D = 1;\n#[A] #[B(1)]\n#[C]\n\/**\n * doc\n *\/\npublic function a(?int \$a, STRING \$b = \x27a\x27, \$c) :?Foo { return null; } }\n#[A]\n\/** \@param int|string|int \$a *\/\nfunction zed$.(\$a = null, ?int \$b = null, int \$c = 1, \$d) { }\n/ if $. % 4 == 2;
        s/^(\s{8,})\}$/$1\}\n$1\$a = \$b !== null ? \$b->c : null; \$a = null === \$b ? 1 : \$b->c();\n$1\$a = \$b !== null && \$b->c !== null;\n$1\$a = ! \$b ? 1 : \$b;\n$1\$a = \x27a\x27 . \x27b\x27 . "c" . "d";\n$1if (\$a\n$1    && \$b ||\n$1    \$c) { foo(); }\n$1foreach (\$a as \$b) { switch (\$b) { case 1: continue; default: if (\$c) { continue; } } }\n$1\$b [1] [2] = \$a ++;\n$1end$. : foo();/ if $. % 11 == 0;
        s/^final class/final readonly class/;
        s/^(class|interface|trait) /readonly final  $1  /;
        s/\bself::/static::/g if $. % 2 == 0;
        s/ (implements|extends) (\w+)/ $1\n        $2/ if $. % 2 == 0 && !m{//|^\s*[*#]};
        s/^(\s*)(public|protected) (static )?function (\w+)\(/$1$3 $2 function  $4 ( /;
        s/^(\s*)private function/$1function/;
        s/^(\s*)(private|protected) (\$\w+);$/$1readonly $2 ?int $3, \$other;/;
        s/\?(\w+) (\$\w+) = null/$1 $2 = null/ if $. % 2 == 0;
        s/\?(\w+) (\$\w+)/null|$1 $2/ if $. % 3 == 0;
        s/^(\s+)(->\w+\(.*)$/$1  $2/ if $. % 2 == 0;
        s/^(\s+)(\x27.*),$/$1  $2/ if $. % 5 == 0;
        s/^(\s+)([^\/]*\));$/$1$2\n$1;/ if $. % 7 == 0;
        s/^(\s*)(return|throw|break)\b/$1\$i--; $2/ if $. % 19 == 0;
        s/^(\s*)echo /$1print / if $. % 2 == 0;
        s/^(\s{8,})\}$/$1\}\n$1\$a = \$a ?? 5;\n$1\$b->c[1] += 1;\n$1unset(\$a); unset(\$b, \$c);\n$1\{ die(); }/ if $. % 29 == 0;
        s/\(\$(\w+)\)/(isset(\$$1) ? \$$1 : 1)/ if $. % 13 == 0 && !/\b(fn|function|use)\b/i;
        s/if \((\$\w+)\) /if (isset($1) && isset(\$b[0]) && isset(\$c)) /;
        s/\{\@(link|see|inheritdoc)(.*?)\}/{{ \@$1 $2 }}/gi if $. % 2 == 0;
        s/\@return (self|static|\$this)\b/\@return \@$1/ if $. % 2 == 0;
        s/^(use [\w\\]+\\)(\w+);$/$1\{$2};/ if $. % 4 == 1;
        s/(\@param) ([^\s\$]+) \$(\w+)/("\@params $2 \$$3", "$1 \$$3 $2", "$1 $2", "$1 $2 &\$$3", "$1 $2 \$$3 $3.", "$1 $2 \$${3}s", "$1 \$$3", "$1 $2 $3", "\@phpstan-param   $2  \$$3 $3")[$. \/ 2 % 9]/e if $. % 2 == 0;
        s/(\@return) (\S+)$/$1 $2 \$foo/ if $. % 7 == 1;
        s/\@(return|var)(?= [\w\\])/\@$1s/ if $. % 13 == 2;
        s/\@var\b/\@type/ if $. % 13 == 3;
        s/\/\*\* \@var/\/* \@var/ if $. % 13 == 4;
        s/^( +)(\$\w+)( = .*;)$/$1 . ("\/**\n$1 * \@var int\n$1 *\/", "\/** \@var int[] *\/", "\/* \@var int $2 *\/", "\/*\n$1 *\n$1 * \@var int\n$1 *\/", "\/** \@var Foo \$this *\/", "\/\/ \@var int $2", "\/\/ \@param $2", "\/**\n$1 * \@type int $2\n$1 *\/", "\/\/ TODO: Change the autogenerated stub", "\/*\n$1 * \@var int $2\n$1 *\/")[$. % 10] . "\n$1$2$3"/e if $. % 3 == 1;
        s/^(\s+)((?:(?:public|protected|private|static) +)+function +(\w+) ?\(.*)$/$1 . ("\/**\n$1 * The $3.\n$1 *\/", "\/**\n$1 * Created by PhpStorm.\n$1 * User: foo\n$1 *\/", "\/** \@required *\/", "#[Required]", "\/**\n$1 * $3 event\n$1 * \@final\n$1 *\/", "\/\/ TODO: Implement $3() method.", "\/**\n$1 * Foo constructor.\n$1 *\/", "\/**\n$1 * \@param int\n$1 * \@param string foo\n$1 *\/")[$. % 8] . "\n$1$2"/ie if $. % 3 == 2;
        s/^((?:abstract |final )?class (\w+))/("\/**\n * Class $2\n *\/", "\/\/ class $2", "\/**\n * $2\n *\/", "\/**\n * Class representing $2\n * \@final\n *\/")[$. % 4] . "\n$1"/e;
        s/(?<=[ (])(true|false|null)\b(?=[,;)])/\\$1/g if $. % 5 == 2 && !/^\s*\*/;
        s/^( +)(\$\w+ = )\[(\x27\w+\x27 => .*)\];$/$1$2\[\n$1$3\];/ if $. % 4 == 0;
        s/^(use [\w\\]+\\)(\w+);$/$1\{$2, function foo, Bar as Baz,};/ if $. % 9 == 2;
        s/^(use (?!function|const)[\w\\]+);$/$1, Foo\\Bar;\nuse function a\\b;/ if $. % 11 == 3;
        s/^(    use \w+);$/$1, OtherTrait;/;
        s/(new [\w\\]+)\(\)/$1/g if $. % 2 == 0;
        s/\$this->(\w+)/\$this->\$$1/ if $. % 23 == 0;
        s/\@(param|return|var) int\b/\@$1 integer/ if $. % 2 == 0;
        s/\@(param|return|var) (string|bool|array)\b/\@$1 \u$2/ if $. % 3 == 0;
        s/^(.*)\} (else|elseif|catch|finally|while)\b/my ($v, $w) = ($1, $2); my ($i) = $v =~ m{^(\s*)}; "$v}\n$i$w"/e if $. % 2 == 0;
        s/(?<=[\w\x27]), (?=[\w\x27])/ , /g if $. % 3 == 2;
        s/\((?=[\$\w\x27"])/( /g if $. % 4 == 2;
        s/(?<=[\w\x27"\])])\)/ )/g if $. % 6 == 1;
        s/(?<=\w)\|(?=[\w\\])/ | /g if $. % 2 == 1 && !/\*/;
        s/(?<=\w) (?=\$\w+[,)])/  /g if $. % 5 == 1;
        s/ \? (?!>)/?/g if $. % 2 == 0;
        s/ : /:/g if $. % 3 == 0;
        s/(?<![\w\])}\x27" ])\[(\x27\w+\x27(?:, \x27\w+\x27)*)\]/array($1)/g if $. % 3 == 1;
        s/^(\s*)\[([^\[\]]*)\] = /$1list($2) = /;
        s/\\(Exception|Closure|Throwable|DateTime|Countable|stdClass)\b/\\\U$1/g if $. % 2 == 0;
        s/\b(count|sprintf|in_array|strlen|substr|array_map|implode)\(/\U$1(/g if $. % 4 == 1;
        s/\$this->/\$this?->/g if $. % 8 == 5;
        s/ \{\}$/\n{\n}/ if $. % 2 == 0;
        s/\@(param|return) (\w+)\|(\w+)/\@$1 $2|$3|\U$2/ if $. % 3 == 0;
        s/\bbreak;/continue;/ if $. % 3 == 0;
        s/\@var (\S+)/\@var \$foo $1/ if $. % 5 == 1 && !/\$/;
        s/\@var (\S+)$/\@var $1 \$foo/ if $. % 5 == 2;
        s/\/\*\* \@var (\S+) (\$\w+) /\/**\@var $1   $2/;
        s/inheritdoc/INHERITDOC/i if $. % 2 == 0;
        s/^(\s*)\*$/$1*\n$1*/ if $. % 2 == 0;
        s/^    (\s*\*)/$1/ if $. % 10 == 0;
        s/#\[(\w+)\]/#[$1()]/;
        s/^    /\t/ if $. % 6 == 5;
        s/^(\s*)\}$/$1    return;\n$1\}/ if $. % 9 == 4;
        s/(?<=\w)\\(?=\w)/ \\ /g if $. % 5 == 0 && /^(use|namespace) /;
        s/, (?=\S)/,/g if $. % 3 == 2;
        s/\b(require|include)(_once)? /$1$2  /;
        s/(\x27[\w ]+)(?=\x27)/$1\xc2\xa0\\\\\$a/ if $. % 23 == 4 && !m{["\\]|<<<|call_user_func};
        s/(?<=\w) (?=\w+ \w+\.$)/\xe2\x80\x8b/ if $. % 7 == 1;
        s/(?<!\\)\x27([\w ]+)\x27/"$1"/g if $. % 2 == 0 && !m{["\\]};
        s/(?<=[ (])(["\x27])(?=\w)/b$1/g if $. % 9 == 0;
        s/<<<\x27(\w+)\x27/<<<$1/ unless /\bconst\b/i;
        s/;$/; \$a = 1;/ if $. % 31 == 0 && !/^\s*((public|protected|private|const|use|abstract)\b|\w+;)/i;
        s/^(\s*if \(.*\)) \{$/$1: endif;\n$1 {/ if $. % 43 == 0;
        s/^(\s*)\} else \{$/$1} else {\n$1if (\$a): foo();\n$1else: bar();\n$1endif;/ if $. % 5 == 0;
        s/^(\s{8,})\}$/$1}\n$1while (\$a): foo(); endwhile;/ if $. % 47 == 0;
        s/^(use .*\\(\w+));$/$1 as $2;/ if $. % 6 == 1;
        s/^(use .*;)$/$1\n\n/ if $. % 5 == 2;
        s/([(,:?|] ?)(int|string|bool|array|void|mixed)\b/$1\U$2/g if $. % 5 == 3;
        s/ = (\$\w+);/ = (unset) $1;/ if $. % 4 == 3;
        s/^(\s*)\*\/$/$1* \@return void\n$1*\// if $. % 8 == 1;
        s/^(\s*)\*\/$/$1* \@access private\n$1* \@package Foo\n$1*\// if $. % 8 == 2;
        s/^(\s*)\*\/$/$1*\n$1*\/\n/ if $. % 8 == 3;
        s/^(\s*)\/\*\*$/$1\/** *\/\n$1\/**/ if $. % 6 == 2;
        s/^(\s*)\/\*\*$/$1\/**\n$1 */ if $. % 6 == 3;
        s/\b(function|return|if|else|foreach|as|class|public|private|static|new|use|namespace|true|false|null|self|parent|__dir__|__class__)\b/\U$1/gi if $. % 3 == 0;
        s/\@RETURN \(/\@return (/;
        s/(?<!\$)\belseif\b/else if/g;
        s/(?<=\w)->(?=\w)/ -> /g if $. % 4 == 0;
        s/!=(?!=)/<>/g;
        s/\((int|bool|string|array)\)/(\U$1)/g if $. % 2 == 0;
        s/\(int\)/(integer)/g;
        s/\b(__construct|__toString|__get)\(/\U$1(/g;
        s/;(\s*\?>)/$1/ if $. % 2 == 0;
        s/^<\?php\n/<?php /  if $. % 3 == 1;
        s/^<\?php\b/<?/ if $. % 3 == 2;
        s/;\n/;  \n/ if $. % 5 == 0;
        s/;\n/ ;\n/ if $. % 7 == 0;
        s/^\n/  \t\n/ if $. % 2 == 0;
        s/^namespace /  namespace / if $. % 2 == 1;
        s/;$/;;/ if $. % 23 == 0;
        s/; (?=\S)/;\t /g if $. % 2 == 0;
        s/;(?=[ \t]+\S)/; ;/ if $. % 29 == 0;
        s/ => /\n    =>\n / if $. % 19 == 0;
        s/\[(?=[\w\$\x27"])/[ /g if $. % 5 == 1;
        s/(?<=[\w\x27"])\]/ ]/g if $. % 5 == 2;
        s/(?<=\w)\[/ [/g if $. % 11 == 0;
        s/\[\]/[ ]/g if $. % 3 == 0;
        s/^use (?!function|const)(?=\w)/use \\/i if $. % 3 == 1;
        s/::/ :: /g if $. % 4 == 1;
        s/\(bool\) ?/!!/gi if $. % 2 == 0;
        s/\((\w+)\) (?=\$)/( $1 )/g;
        s/^(\s*(?:case|default)\b.*):$/$1;/i if $. % 2 == 0;
        s/\b0x([0-9a-f]+)/0X$1/gi;
        s/declare\(strict_types=1\)/declare ( strict_types = 1 )/i if $. % 2 == 0;
        s/^(\s*)\{$/$1\{\n/ if $. % 3 == 0;
        s/^(\s*namespace .*;)$/$1\n\n/i if $. % 2 == 0;
        s/\) ?: ?(?=[\w?\\])/) :/g if $. % 2 == 0;
        s/(?<=\w)(\+\+|--)/ $1/g;
        s/!(?=\$)/! /g;
        s/(?<=[(, ])\?(?=[\w\\])/? /g;
        s/(?<=\w)\((?=[\$\x27"\w)])/ (/g if $. % 6 == 0;
        s/#\[(.*)\]$/#[ $1 ]/;
        s/\/\/ /\/\// if $. % 2 == 0;
        s/^(\s*)\/\/ (.*)$/$1# $2/ if $. % 4 == 1;
        s/^(\s*)\/\/ ?((?:(?!\*\/).)*)$/$1\/* $2 *\// if $. % 4 == 3;
        s/^(\s*)\*\/$/$1***\// if $. % 3 == 0;
        s/^(\s*)\/\*$/$1\/***/;
        s/^(\s*)\}$/$1\}\n$1\/\/\n$1#/ if $. % 13 == 0;
        s/^(?=(?:final |abstract |readonly )*class )/#[AsCommand("a:b", description : \x27(x , y) \x27 )]\n#[\\Foo\\Route(\x27\/a\x27,name: "b",methods : [\x27GET\x27, "POST"],), Bar(1, 2)]\n#[IsGranted("A")]\n/i if $. % 2 == 0;
        s/^(\s{8,})\}$/$1\}\n$1\$a = \$this->foo(\$b, \/* c *\/ \$c,\n$1 \$d , \/\/ e\n$1 fn (\$x) => \$x,)->bar(1)->baz([\x27a\x27 => 1, \x27b\x27 => [1,2]])->qux();\n$1if (\$a) \/\/ f\n$1\{ foo(); } else \/* g *\/ { bar(); }\n$1\$a = new class (1,2) extends A implements\nB { const A = 1,\nB = 2; public function b(): int|null { return 1; } };\n$1\$a = function () { yield   from   [1]; };\n$1foreach (\$a as [\$b,\$c]) foo(\$b);\n$1\$a = "x {\$b->c(\n1, 2)->d(3)->e()} y";/ if $. % 11 == 3;
        s/^(\s*\*.*)$/$1 \t/ if $. % 7 == 0;
        s/\n/\r\n/ if $. % 17 == 0;
        s/^(?=<\?)/\xEF\xBB\xBF/ if $. % 5 == 0;
        s/(\$\w+)\[(\d+)\]/$1\{$2\}/g if $. % 3 == 0;
        s/(\$\w*)o(?=\w*)/$1\xd0\xbe/ if $. % 13 == 6;
        s/(->\w*)e(?=\w*\()/$1\xd0\xb5/ if $. % 13 == 8;
        s/"\$b\[ ?c ?\]/"\$b[c]/; # a space in there is an error
        $_ .= "?>\n" if eof && $. % 3 == 0;
        $_ .= "\n\n" if eof'
    # PHP accepts no variables in a constant
    find "$work/src" -name '*.php' -print0 | sort -z | xargs -0 -P"$(nproc)" -n200 perl -0777 -pi -e '
        s/(\bconst\b[^;]*<<<"?(\w+)"?\s*\n)(.*?)(?=\n\s*\2\b)/my ($h, $v) = ($1, $3); $v =~ s{(?<!\\)\$}{\\\$}g; "$h$v"/gise'
fi

# after the mutations, as those depend on the files before
if [ -n "$shard" ]; then
    find "$work/src" -name '*.php' | sort | awk -v n="${shard%/*}" -v total="${shard#*/}" 'NR % total != n % total' | tr '\n' '\0' | xargs -0 -r rm
fi

"$root/rust/bin/neutralize.sh" "$work/src"

# a rule that undoes another runs apart from it
rules_with() {
    grep -l "$1" "$root"/rust/src/rules/*.rs | xargs grep -hoE 'r"(PhpCsFixer|Symplify|PHP_CodeSniffer|SlevomatCodingStandard)\\[^"]+"' \
        | sed 's/^r"//;s/"$//' | sort
}
rules_with 'fn is_opposite' > "$work/opposites.txt"
rules_with '^impl ReportOnly' > "$work/reports.txt"

# ClassKeywordRemove: blink resolves names that other rules write to the wrong class
# AlphabeticallySortedByKeys: blink drops commas, moves "...$a" to the front, and
# stops at arrays in arrays
# RequireYodaComparison: writes the "!($a && (0 === $b))" that UselessParentheses breaks
# in blink
# DisallowShortArraySyntax: blink writes "array($a) = $b", which is no PHP
# ArrayIndent: blink, unlike ECS, leaves the "]" of an array at the end of another one
# FullyQualifiedGlobalFunctions: blink writes "\eval()", and "\foo()" for the foo() of the namespace
# OperatorBracket: blink writes "($a ?? $b ??) null"
# PEAR's FunctionCallSignature: blink indents the end of a heredoc, but not its text
# ArrayDeclaration: blink writes a second comma behind the one of a heredoc
# FullyQualifiedExceptions, ReferenceUsedNamesOnly: blink writes the name over the whole
# string or heredoc it is from, or over "#["
# EarlyExit: with UselessParentheses, blink turns "!($a & 1 !== 0)" into "!$a & 1 !== 0";
# with the opposite rules, it writes "} else continue;" over the code
# DeclareStrictTypes: blink writes the declare behind HTML or a byte order mark,
# where PHP fails
# RequireMultiLineCall: blink indents empty lines and tabs the text of strings
# PsrAutoloading: blink writes "class function" in function.php
# ClosingDeclarationComment, TraitUseSpacing, UseSpacing: blink deletes the code or the
# comments next to what they change
"$rust" list-checkers --all \
    | grep -vE '(ArrayDeclarationSniff|DeclareStrictTypesSniff|EarlyExitSniff|RequireMultiLineCallSniff|FullyQualifiedExceptionsSniff|PsrAutoloadingFixer|ReferenceUsedNamesOnlySniff|ClassKeywordRemoveFixer|AlphabeticallySortedByKeysSniff|ArrayIndentSniff|DisallowShortArraySyntaxSniff|ClosingDeclarationCommentSniff|FullyQualifiedGlobalFunctionsSniff|OperatorBracketSniff|PEAR\\Sniffs\\Functions\\FunctionCallSignatureSniff|RequireYodaComparisonSniff|TraitUseSpacingSniff|\\UseSpacingSniff)$' \
    | grep -vxFf "$work/reports.txt" | sort > "$work/rules.txt"

failed=0
for set in rest opposites; do
    if [ "$set" = rest ]; then
        comm -23 "$work/rules.txt" "$work/opposites.txt"
    else
        comm -12 "$work/rules.txt" "$work/opposites.txt"
    fi | jq -R . | jq -s '{rules: .}' > "$work/rules.json"

    rm -rf "$work/blink-out" "$work/rust-out"
    cp -r "$work/src" "$work/blink-out"
    cp -r "$work/src" "$work/rust-out"

    # both lint each fixed file with $BLINK_PHP; /bin/true skips that
    BLINK_PHP=/bin/true "$work/blink" --config "$work/rules.json" --fix --no-diffs "$work/blink-out"/* > /dev/null || true
    BLINK_PHP=/bin/true "$rust" --config "$work/rules.json" --fix --no-diffs "$work/rust-out"/* > /dev/null || true

    # a mutation can break the syntax, and nothing defines how to fix such a file
    if [ "$mutate" = 1 ]; then
        php -v > /dev/null
        (cd "$work/blink-out" && find . -name '*.php' -print0 | sort -z) | while IFS= read -r -d '' file; do
            if ! cmp -s "$work/blink-out/$file" "$work/rust-out/$file" && ! php -d short_open_tag=1 -l "$work/src/$file" > /dev/null 2>&1; then
                echo "left out, the mutated source is not valid PHP: $file"
                rm "$work/blink-out/$file" "$work/rust-out/$file"
            fi
        done
    fi

    if diff -r "$work/blink-out" "$work/rust-out" > "$work/diff-$set.txt"; then
        echo "parity of $(jq '.rules | length' "$work/rules.json") rules: no differences"
        continue
    fi
    echo "parity: blink and ecs-rust differ in $(grep -c '^diff -r' "$work/diff-$set.txt") files"
    head -200 "$work/diff-$set.txt"
    failed=1
done

# SyntaxSniff runs "php -l" on each file, so its time is PHP's; both ports have a unit test for it
grep -v '\\SyntaxSniff$' "$work/reports.txt" | jq -R . | jq -s '{rules: .}' > "$work/rules.json"
"$work/blink" --config "$work/rules.json" --output-format=json "$work/src"/* \
    | jq -r '.files[].errors[]? | "\(.file_path):\(.line): \(.message) (\(.source_class))"' | sort > "$work/blink-errors.txt" || true
"$rust" --config "$work/rules.json" --output-format=json "$work/src"/* \
    | jq -r '.files[].errors[]? | "\(.file_path):\(.line): \(.message) (\(.source_class))"' | sort > "$work/rust-errors.txt" || true
if [ "$mutate" = 1 ]; then
    { diff "$work/blink-errors.txt" "$work/rust-errors.txt" || true; } \
        | sed -nE 's/^[<>] (.*\.php):[0-9]+: .*/\1/p' | sort -u | while IFS= read -r file; do
            if ! php -d short_open_tag=1 -l "$file" > /dev/null 2>&1; then
                echo "left out, the mutated source is not valid PHP: ${file#"$work/src/"}"
                echo "$file:" >> "$work/invalid.txt"
            fi
        done
    if [ -s "$work/invalid.txt" ]; then
        for errors in "$work/blink-errors.txt" "$work/rust-errors.txt"; do
            grep -avFf "$work/invalid.txt" "$errors" > "$errors.valid" || true
            mv "$errors.valid" "$errors"
        done
    fi
fi
if diff "$work/blink-errors.txt" "$work/rust-errors.txt" > "$work/diff-errors.txt"; then
    echo "parity of $(jq '.rules | length' "$work/rules.json") report-only rules: $(wc -l < "$work/rust-errors.txt") errors, no differences"
else
    echo "parity: blink and ecs-rust report $(grep -c '^[<>]' "$work/diff-errors.txt") different errors"
    head -100 "$work/diff-errors.txt"
    failed=1
fi
exit "$failed"
