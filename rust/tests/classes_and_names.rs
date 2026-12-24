use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    ClassKeyword, ClassKeywordRemove, FinalClass, NativeConstantInvocation,
    NativeFunctionInvocation, NoBreakComment, NoNullPropertyInitialization, NoPhp4Constructor,
};
use ecs_rust::stream::Stream;

#[track_caller]
fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    let mut s = Stream::from_source(src.as_bytes());
    let changed = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    assert_eq!(String::from_utf8(s.render()).unwrap(), want);
    assert_eq!(changed, src != want);
}

#[track_caller]
fn assert_keeps(f: &dyn Fixer, src: &str) {
    assert_fixes(f, src, src);
}

#[test]
fn null_default_in_nested_anonymous_class() {
    assert_fixes(
        &NoNullPropertyInitialization,
        "<?php new class([new class { public $x = null; }]) { var $y = NULL, $z = \\null; };",
        "<?php new class([new class { public $x; }]) { var $y, $z; };",
    );
    assert_keeps(
        &NoNullPropertyInitialization,
        "<?php class A { public ?int $a = null; function b($c = null) { static $d = null; } }",
    );
}

#[test]
fn functions_of_the_file_keep_the_slash() {
    let f = &NativeFunctionInvocation::default();
    assert_fixes(
        f,
        "<?php namespace A; \\foo(strlen($a));",
        "<?php namespace A; foo(\\strlen($a));",
    );
    assert_keeps(f, "<?php namespace A; use function B\\foo; \\foo();");
    assert_keeps(f, "<?php namespace A; function foo() {} \\foo();");
    assert_keeps(f, "<?php namespace A; function count() {} count();");
}

#[test]
fn constants_of_the_file_keep_their_meaning() {
    let f = &NativeConstantInvocation::default();
    assert_fixes(
        f,
        "<?php namespace A; echo PHP_EOL, \\FOO, Foo\\BAR;",
        "<?php namespace A; echo \\PHP_EOL, FOO, Foo\\BAR;",
    );
    assert_keeps(f, "<?php namespace A; const A = 1, E_ALL = 1; echo E_ALL;");
    assert_keeps(f, "<?php namespace A; const FOO = 1; echo \\FOO;");
    assert_keeps(f, "<?php namespace A; use const B\\FOO; echo \\FOO;");
}

#[test]
fn only_strings_with_a_class_name_become_class() {
    let f = &ClassKeyword;
    assert_fixes(
        f,
        r#"<?php foreach (['A\B', "C\\D"] as $a) {} if ($a == 'A\B'or $b) {}"#,
        r#"<?php foreach ([\A\B::class, \C\D::class] as $a) {} if ($a == \A\B::class or $b) {}"#,
    );
    assert_keeps(
        f,
        r#"<?php echo "Foo\nBar", "a\x41b", 'a\b'(1), 'a\1', "a\b$c";"#,
    );
}

#[test]
fn class_names_resolve_like_php_does() {
    let f = &ClassKeywordRemove;
    for (use_, name, want) in [
        ("use B\\{C, D as E};", "C", "B\\C"),
        ("use B\\{C, D as E};", "E\\F", "B\\D\\F"),
        ("use B\\C, D\\E;", "E", "D\\E"),
        ("use B\\MyFoo;", "Foo", "A\\Foo"),
        ("use B\\C;", "c\\D\\E\\F", "B\\C\\D\\E\\F"),
        ("use B\\C;", "\\C", "C"),
        ("use B\\C;", "namespace\\C", "A\\C"),
    ] {
        assert_fixes(
            f,
            &format!("<?php namespace A; {use_} echo {name}::class;"),
            &format!("<?php namespace A; {use_} echo '{want}';"),
        );
    }
    assert_keeps(
        f,
        "<?php echo $a::class, $a->b::class, A::B::class, A::class(), static::class;",
    );
}

#[test]
fn parents_in_the_file_do_not_become_final() {
    assert_fixes(
        &FinalClass,
        "<?php class A {} class B extends \\A {} /** @Entity */ class C {} #[ORM\\Entity] class D {}",
        "<?php class A {} final class B extends \\A {} /** @Entity */ class C {} #[ORM\\Entity] class D {}",
    );
}

#[test]
fn php4_constructors() {
    let f = &NoPhp4Constructor;
    assert_fixes(
        f,
        "<?php class A extends B { function A() { parent::B(); $this->B(1); } } class C { function d() { $this->B(); } }",
        "<?php class A extends B { function __construct() { parent::__construct(); parent::__construct(1); } } class C { function d() { $this->B(); } }",
    );
    assert_fixes(
        f,
        "<?php class A { #[B] function A($a) { $this->__construct($a); } #[C] function __construct($a) {} }",
        "<?php class A { #[C] function __construct($a) {} }",
    );
    assert_fixes(
        f,
        "<?php class A { function A() { new class { function __construct() {} }; } }",
        "<?php class A { function __construct() { new class { function __construct() {} }; } }",
    );
    assert_fixes(
        f,
        "<?php class A extends B { function A() { $this?->__construct(); } } class C { function C() { $this->__construct(); } }",
        "<?php class A extends B { function __construct() { parent::__construct(); } } class C { function __construct() { $this->__construct(); } }",
    );
    assert_keeps(f, "<?php NAMESPACE B; class A { function A() {} }");
}

#[test]
fn no_break_comments() {
    let f = &NoBreakComment::default();
    assert_fixes(
        f,
        "<?php\nswitch ($a) {\n    case 1:\n        foo();\n\n    case 2:\n        // no break\n        return;\n    case 3: exit;\n    default:\n}\n",
        "<?php\nswitch ($a) {\n    case 1:\n        foo();\n\n        // no break\n    case 2:\n        return;\n    case 3: exit;\n    default:\n}\n",
    );
    assert_fixes(
        f,
        "<?php\nswitch ($a) {\n    case 1:\n        // no break\n        foo();\n    case 2:\n}\n",
        "<?php\nswitch ($a) {\n    case 1:\n        foo();\n        // no break\n    case 2:\n}\n",
    );
    assert_keeps(f, "<?php enum A { case B; case C; }");
}
