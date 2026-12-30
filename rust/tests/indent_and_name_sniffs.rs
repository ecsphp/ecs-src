//! Sniffs that indent and sort code or resolve names, with the results that ECS
//! itself gives, apart from where it breaks the code.

use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    ArrayDeclarationSniff, ClassStructure, DisallowTabIndentSniff, FullyQualifiedExceptions,
    PearScopeIndentSniff, PsrAutoloading, ReferenceUsedNamesOnly, ScopeIndentSniff, UnusedUses,
};
use ecs_rust::runner::{fix_source, fix_source_of};

fn fix(f: impl Fixer + 'static, src: &str) -> String {
    String::from_utf8(fix_source(&[Box::new(f)], src.as_bytes()).0).unwrap()
}

fn assert_fixes<F: Fixer + 'static>(f: fn() -> F, src: &str, want: &str) {
    assert_eq!(fix(f(), src), want);
    assert_eq!(fix(f(), want), want, "a second run changes the result");
}

fn assert_keeps(f: impl Fixer + 'static, src: &str) {
    assert_eq!(fix(f, src), src);
}

/// "exit" owns its parentheses, as "isset" and the other constructs do.
#[test]
fn scope_indent_closes_exit_at_its_statement() {
    assert_fixes(
        ScopeIndentSniff::default,
        "<?php
function a($x)
{
    if ($x) {
            exit(
                1
        );
    }
    return isset(
        $x
            );
}
",
        "<?php
function a($x)
{
    if ($x) {
            exit(
                1
            );
    }
    return isset(
        $x
            );
}
",
    );
}

#[test]
fn scope_indent() {
    assert_fixes(
        ScopeIndentSniff::default,
        r"<?php
class A {
  function b($c) {
      if ($c) {
    d();
        // note
            } else {
          e([
      1,
            ]);
      }
    switch ($c) {
    case 1:
      f();
    break;
    default:
    g();
    }
    $x = function () {
    return 1;
    };
    return <<<XX
  text
XX;
  }
}
",
        r"<?php
class A {
    function b($c) {
        if ($c) {
            d();
            // note
        } else {
            e([
            1,
            ]);
        }
        switch ($c) {
            case 1:
                f();
    break;
            default:
                g();
        }
        $x = function () {
            return 1;
        };
        return <<<XX
  text
XX;
    }
}
",
    );
    assert_fixes(
        ScopeIndentSniff::default,
        r"<div>
  <?php if ($a): ?>
<p><?php foreach ($b as $c) {
echo $c;
} ?></p>
  <?php endif; ?>
</div>
<?php
namespace A {
    function b()
    {
      return match (true) {
        1 => 2,
        default => 3,
      };
    }
}
#[Foo(
  1
)]
class C {
/**
* Doc
*/
public function d() {
return $this
->e()
        ->f(function () {
   return 1;
});
}
}
",
        r"<div>
  <?php if ($a): ?>
<p><?php foreach ($b as $c) {
    echo $c;
   } ?></p>
  <?php endif; ?>
</div>
<?php
namespace A {
    function b()
    {
        return match (true) {
            1 => 2,
            default => 3,
        };
    }
}
#[Foo(
  1
)]
class C {
    /**
     Doc
*/
    public function d() {
        return $this
        ->e()
        ->f(function () {
            return 1;
        });
    }
}
",
    );
}

#[test]
fn pear_scope_indent() {
    assert_fixes(
        PearScopeIndentSniff::default,
        r"<?php
class A {
  function b($c) {
      if ($c) {
    d();
        // note
            } else {
          e([
      1,
            ]);
      }
    switch ($c) {
    case 1:
      f();
    break;
    default:
    g();
    }
    $x = function () {
    return 1;
    };
    return <<<XX
  text
XX;
  }
}
",
        r"<?php
class A {
    function b($c) {
        if ($c) {
            d();
            // note
        } else {
            e([
            1,
            ]);
        }
        switch ($c) {
        case 1:
            f();
    break;
        default:
            g();
        }
        $x = function () {
            return 1;
        };
        return <<<XX
  text
XX;
    }
}
",
    );
    assert_fixes(
        PearScopeIndentSniff::default,
        r"<div>
  <?php if ($a): ?>
<p><?php foreach ($b as $c) {
echo $c;
} ?></p>
  <?php endif; ?>
</div>
<?php
namespace A {
    function b()
    {
      return match (true) {
        1 => 2,
        default => 3,
      };
    }
}
#[Foo(
  1
)]
class C {
/**
* Doc
*/
public function d() {
return $this
->e()
        ->f(function () {
   return 1;
});
}
}
",
        r"<div>
  <?php if ($a): ?>
<p><?php foreach ($b as $c) {
    echo $c;
   } ?></p>
  <?php endif; ?>
</div>
<?php
namespace A {
    function b()
    {
        return match (true) {
            1 => 2,
            default => 3,
        };
    }
}
#[Foo(
  1
)]
class C {
    /**
     Doc
*/
    public function d() {
        return $this
        ->e()
        ->f(function () {
            return 1;
        });
    }
}
",
    );
}

#[test]
fn array_declaration() {
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = [ ];
",
        r"<?php
$a = [];
",
    );
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = array(1,2 , 3);
",
        r"<?php
$a = array(
      1,
      2,
      3,
     );
",
    );
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = [1 => 2, 3=>4];
",
        r"<?php
$a = [
      1 => 2,
      3 => 4,
     ];
",
    );
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = ARRAY ('a'=>1);
",
        r"<?php
$a = array('a' => 1);
",
    );
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = array(
    'one' => 1,
    'three' => 3
);
",
        r"<?php
$a = array(
      'one'   => 1,
      'three' => 3,
     );
",
    );
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = [
  1, 2,
    'x' ,
];
",
        r"<?php
$a = [
      1,
      2,
      'x',
     ];
",
    );
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = [
    'a' => [
        'b' => 1,
        'long' => 2,
    ],
    'cc'   => fn ($x) => [$x, 1],
    $d => foo(1, [
        2, 3,
    ]),
];
",
        r"<?php
$a = [
      'a'  => [
               'b'    => 1,
               'long' => 2,
              ],
      'cc' => fn ($x) => [
                          $x,
                          1,
                         ],
      $d   => foo(1, [
                      2,
                      3,
                     ]),
     ];
",
    );
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = [
    <<<XX
    text
    XX
    ,
    <<<XX
    text
    XX,
    1,
];
",
        r"<?php
$a = [
      <<<XX
    text
    XX
,
      <<<XX
    text
    XX,
      1,
     ];
",
    );
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = [1,
    2];
",
        r"<?php
$a = [
      1,
      2,
     ];
",
    );
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
foo(array(
    1,
    // note
    2, // two

    3
));
",
        r"<?php
foo(array(
     1,
    // note
     2, // two

     3,
    ));
",
    );
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = [...$b, 'c' => 1];
",
        r"<?php
$a = [
...$b,
      'c' => 1,
     ];
",
    );
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = [
    ...$b,
    1 ? 2 : 3,
];
",
        r"<?php
$a = [
      ...$b,
      1 ? 2 : 3,
     ];
",
    );
}

/// ECS writes a second comma behind the one of the heredoc.
#[test]
fn array_declaration_keeps_comma_of_heredoc() {
    assert_fixes(
        || ArrayDeclarationSniff,
        r"<?php
$a = [
    'a' => <<<'XX'
        text
        XX,
    'long' => 1,
];
",
        r"<?php
$a = [
      'a'    => <<<'XX'
        text
        XX,
      'long' => 1,
     ];
",
    );
}

#[test]
fn class_structure() {
    assert_fixes(
        || ClassStructure,
        r"<?php
abstract class A {
    private function z() {}

    /** Doc */
    #[Attr]
    public function y() { $a = 1; }
    public static function make(): self { return new self(); }
    public static function other(): int { return 1; }
    /** @return static */
    public static function lazy() {}
    final public function fin() {}
    abstract protected function abs();
    public function __get($a) {}
    public function __construct(private int $q) {}
    private static $s = [1];
    protected ?int $p = 1, $pp;
    public $x; // trailing
    private const C = 1;
    const D = 2;
    use T { a as b; }
    use U;
}
",
        r"<?php
abstract class A {
	use T { a as b; }
	use U;
	const D = 2;
	private const C = 1;
	public $x;
	protected ?int $p = 1, $pp;
	private static $s = [1];
	final public function fin() {}
	abstract protected function abs();
	public function __construct(private int $q) {}
	public static function make(): self { return new self(); }
	/** @return static */
	public static function lazy() {}
	/** Doc */
	#[Attr]
	public function y() { $a = 1; }

	public static function other(): int { return 1; }
    private function z() {}
    public function __get($a) {}// trailing

}
",
    );
    assert_fixes(
        || ClassStructure,
        r"<?php
enum E: string {
    public function a() { return new class { public $q; const Z = 1; }; }
    const X = self::B;
    case B = 'b';
    use T;
}
interface I { public function a(); const B = 1; }
trait T2 { abstract static private function q(); public string $h { get => 1; } private int $k = 1; public int $l; }
final class F { function b() {} var $a; public private(set) int $z; static function c(): ?F {} }
",
        r"<?php
enum E: string {
	use T;
	case B = 'b';
	const X = self::B;
	public function a() { return new class { public $q; const Z = 1; }; }
}
interface I { public function a(); const B = 1; }
trait T2 { abstract static private function q(); public string $h { get => 1; } private int $k = 1; public int $l; }
final class F { function b() {} var $a; public private(set) int $z; static function c(): ?F {} }
",
    );
}

#[test]
fn fully_qualified_exceptions() {
    assert_fixes(
        FullyQualifiedExceptions::default,
        r"<?php
namespace A;
use Foo\BarException;
use Foo\Thing as MyException;
use Throwable;
use TypeError;
use Foo\SyntaxError;
try { a(); } catch (BarException | MyException $e) {} catch (Throwable $t) {} catch (TypeError | SyntaxError | ValueError $x) {}
throw new LocalException(namespace\OtherException::class);
#[Foo(BarException::class)]
function x(): \Exception { return Exception::A; }
",
        r"<?php
namespace A;
use Foo\BarException;
use Foo\Thing as MyException;
use Throwable;
use TypeError;
use Foo\SyntaxError;
try { a(); } catch (\Foo\BarException | MyException $e) {} catch (\Throwable $t) {} catch (\TypeError | SyntaxError | ValueError $x) {}
throw new \A\LocalException(\A\namespace\OtherException::class);
#[Foo(BarException::class)]
function x(): \Exception { return \A\Exception::A; }
",
    );
    assert_fixes(
        FullyQualifiedExceptions::default,
        r"<?php
try { a(); } catch (Exception | Error | Foo\BarException $e) { throw new ErrorException(); }
function exception() {} exception(); echo FooException, 'X\Exception'; $a = new InvalidArgumentException();
",
        r"<?php
try { a(); } catch (\Exception | \Error | \Foo\BarException $e) { throw new \ErrorException(); }
function exception() {} exception(); echo \FooException, 'X\Exception'; $a = new \InvalidArgumentException();
",
    );
}

/// ECS puts the name in the place of the string.
#[test]
fn fully_qualified_exceptions_in_attributes() {
    assert_keeps(
        FullyQualifiedExceptions::default(),
        r"<?php
#[Foo('X\BarException')]
function a() {}
",
    );
}

#[test]
fn reference_used_names_only() {
    assert_fixes(
        ReferenceUsedNamesOnly::default,
        r"<?php
namespace A\B;

use Foo\Bar;
use Foo\Alias as Q;

class C extends \X\Parent_ implements \Foo\Bar, \Countable {
    use \Foo\Alias;
    function d(\C $c, \Y\Bar $b): \A\B\Same {
        \strlen('a'); \PHP_VERSION; \true; \Z\fn(); \Z\CONST_; new Same; \A\B\C::x();
        #[\Attr(\X\Y::class, \Attr::Z)]
        $x = fn(\iterable $a) => \Other\strlen(1);
    }
}
",
        r"<?php
namespace A\B;

use Foo\Bar;
use Foo\Alias as Q;
use X\Parent_;
use Countable;
use A\B\Same;
use function strlen;
use const PHP_VERSION;
use function Z\fn;
use const Z\CONST_;
use iterable;
use Attr;
use X\Y;

class C extends Parent_ implements Bar, Countable {
    use Q;
    function d(\C $c, \Y\Bar $b): Same {
        strlen('a'); PHP_VERSION; \true; fn(); CONST_; new Same; C::x();
        #[Attr(Y::class, Attr::Z)]
        $x = fn(iterable $a) => \Other\strlen(1);
    }
}
",
    );
    assert_fixes(
        ReferenceUsedNamesOnly::default,
        r"<?php
declare(strict_types=1);

$a = new \Foo(); $b = new Foo\Bar(); \strlen('a'); $c = new \Foo\Baz(); $d = \Foo\Baz::class;
",
        r"<?php
declare(strict_types=1);
use Foo\Bar;
use Foo\Baz;

$a = new Foo(); $b = new Bar(); strlen('a'); $c = new Baz(); $d = Baz::class;
",
    );
    assert_fixes(
        ReferenceUsedNamesOnly::default,
        r"<?php

/**
 * File
 */

/** Doc */
class A extends \B\A {} function zed(\B\C $x) {} \Q\zed();
",
        r"<?php

/**
 * File
 */
use B\C;

/** Doc */
class A extends \B\A {} function zed(C $x) {} \Q\zed();
",
    );
}

#[test]
fn reference_used_names_only_in_strings() {
    // the sniff puts the imported name in the place of the line
    assert_fixes(
        ReferenceUsedNamesOnly::default,
        r"<?php

namespace A;

use B\C;

$a = <<<X
one \B\C::D
two
X;
",
        r"<?php

namespace A;

use B\C;

$a = <<<X
Ctwo
X;
",
    );
}

#[test]
fn reference_used_names_only_in_attributes() {
    assert_fixes(
        ReferenceUsedNamesOnly::default,
        r"<?php
#[Foo('\X\Bar')] #[\Baz]
function a() {}
",
        r"<?php
#[Foo('\X\Bar')] #[Baz]
function a() {}
",
    );
}

#[test]
fn unused_uses() {
    assert_fixes(
        UnusedUses::default,
        r"<?php
namespace A;

use Foo\Bar;
use Foo\Baz as Q, Foo\Two;
use Foo\{One, Three};
use function Foo\fa;
use function Foo\fb;
use const Foo\CA;
use const Foo\CB;
use Foo\Doc;
use Foo\Attr;
use Foo\Part;
use Foo\strict;

/** @var Doc $a */
#[Attr]
class C extends bar { function a() { fA(); ca; echo CB; new Part\X; strict(); } }
",
        r"<?php
namespace A;

use Foo\Bar;
use Foo\{One, Three};
use function Foo\fa;
use const Foo\CB;
use Foo\Attr;
use Foo\Part;

/** @var Doc $a */
#[Attr]
class C extends bar { function a() { fA(); ca; echo CB; new Part\X; strict(); } }
",
    );
    assert_fixes(
        UnusedUses::default,
        r"<?php
namespace A { use X\Y; use X\Z; new Y; }
namespace B { use X\Y; use X\Z; new Z; }
",
        r"<?php
namespace A { use X\Y; new Y; }
namespace B { use X\Z; new Z; }
",
    );
    assert_fixes(
        UnusedUses::default,
        r##"<?php
use A\B;
use C;
$a = function () use ($b) {}; ?>
<?php C::d(); echo "{$x->B}"; $b instanceof D;
"##,
        r##"<?php
use C;
$a = function () use ($b) {}; ?>
<?php C::d(); echo "{$x->B}"; $b instanceof D;
"##,
    );
}

#[test]
fn psr_autoloading() {
    let cases = [
        (
            "Foo.php",
            "<?php namespace A; class Other {}",
            "<?php namespace A; class Foo {}",
        ),
        (
            "Dir/Foo.php",
            "<?php class dir_foo { function a() { return new class {}; } }",
            "<?php class Dir_Foo { function a() { return new class {}; } }",
        ),
        (
            "Bar.php",
            "<?php namespace X; interface bar {} $a = Foo::class;",
            "<?php namespace X; interface Bar {} $a = Foo::class;",
        ),
        (
            "Br.php",
            "<?php namespace A { class b {} }",
            "<?php namespace A { class Br {} }",
        ),
        ("En.php", "<?php enum a {}", "<?php enum En {}"),
        (
            "Two.php",
            "<?php class a {} class b {}",
            "<?php class a {} class b {}",
        ),
        ("List.php", "<?php class a {}", "<?php class a {}"),
        ("foo-bar.php", "<?php class a {}", "<?php class a {}"),
        ("stubs/St.php", "<?php class a {}", "<?php class a {}"),
    ];
    for (path, src, want) in cases {
        let path = Path::new("/app").join(path);
        let fixers: [Box<dyn Fixer>; 1] = [Box::new(PsrAutoloading::default())];
        let (fixed, _) = fix_source_of(&fixers, src.as_bytes(), &path, "    ");
        assert_eq!(
            String::from_utf8(fixed).unwrap(),
            want,
            "{}",
            path.display()
        );
    }
    assert_keeps(PsrAutoloading::default(), "<?php class a {}");
}

#[test]
fn psr_autoloading_after_a_rule_that_lexes_again() {
    let fixers: [Box<dyn Fixer>; 2] = [
        Box::new(DisallowTabIndentSniff),
        Box::new(PsrAutoloading::default()),
    ];
    let src = b"<?php\nclass a {\n\tfunction b() {}\n}\n";
    let (fixed, applied) = fix_source_of(&fixers, src, Path::new("/app/Foo.php"), "    ");
    assert_eq!(applied.len(), 2);
    assert!(fixed.starts_with(b"<?php\nclass Foo {\n    function"));
}
