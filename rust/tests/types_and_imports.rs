//! Cases of the type, phpdoc and import rules that blink gets wrong.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::*;
use ecs_rust::stream::Stream;

fn fixed(f: &dyn Fixer, src: &str) -> String {
    let mut s = Stream::from_source(src.as_bytes());
    let _ = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    String::from_utf8(s.render()).unwrap()
}

#[track_caller]
fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    assert_eq!(fixed(f, src), want);
    assert_eq!(fixed(f, want), want, "not stable");
}

#[track_caller]
fn assert_keeps(f: &dyn Fixer, src: &str) {
    assert_eq!(fixed(f, src), src);
}

#[test]
fn declares_types_of_phpdoc() {
    assert_fixes(
        &PhpdocToReturnType::default(),
        "<?php\n/** @return int|string[]|null */\nfunction a() { return 1; }\n/** @return ?Foo */\nfunction b() { return c(); }\n",
        "<?php\n/** @return int|string[]|null */\nfunction a(): int|array|null { return 1; }\n/** @return ?Foo */\nfunction b(): ?Foo { return c(); }\n",
    );
    assert_fixes(
        &PhpdocToParamType::default(),
        "<?php\n/**\n * @param int $a\n * @param Foo[] $b\n */\nfunction a($a, &$b) {}\n",
        "<?php\n/**\n * @param int $a\n * @param Foo[] $b\n */\nfunction a(int $a, array &$b) {}\n",
    );
    assert_fixes(
        &PhpdocToPropertyType::default(),
        "<?php class A {\n/** @var ?int */\nprivate $a = null;\n}\n",
        "<?php class A {\n/** @var ?int */\nprivate ?int $a = null;\n}\n",
    );
}

#[test]
fn declares_no_type_that_php_rejects() {
    // the body, or the name of the method, asks for another type
    for src in [
        "<?php\n/** @return void */\nfunction a() { return 1; }\n",
        "<?php\n/** @return int */\nfunction a() { if (b()) { return; } return 1; }\n",
        "<?php\n/** @return int */\nfunction a() { yield 1; }\n",
        "<?php class A {\n/** @return Foo */\nfunction __toString() { return b(); }\n}\n",
        "<?php\n/** @return object|Foo */\nfunction a() { return b(); }\n",
    ] {
        assert_keeps(&PhpdocToReturnType::default(), src);
    }
    assert_keeps(
        &PhpdocToParamType::default(),
        "<?php\n/** @param string $a */\nfunction a($a = false) {}\n",
    );
    // ArrayAccess::offsetGet(mixed $offset)
    assert_keeps(
        &PhpdocToParamType::default(),
        "<?php class A {\n/** @param int $a */\nfunction offsetGet($a) {}\n}\n",
    );
    for src in [
        "<?php class A {\n/** @var int */\nprivate $a = null;\n}\n",
        "<?php class A {\n/** @var string|callable */\nprivate $a;\n}\n",
    ] {
        assert_keeps(&PhpdocToPropertyType::default(), src);
    }
}

#[test]
fn groups_imports_of_one_namespace() {
    assert_fixes(
        &GroupImport::default(),
        "<?php\nuse A\\B;\nuse function A\\f;\nuse A\\C as D;\n",
        "<?php\nuse A\\{B, C as D};\nuse function A\\f;\n",
    );
    // blink writes "use Foo\{Foo, Foo as Bar};"
    assert_keeps(
        &GroupImport::default(),
        "<?php\nuse Foo;\nuse Foo as Bar;\n",
    );
    // blink moves the second import to the first namespace
    assert_keeps(
        &GroupImport::default(),
        "<?php\nnamespace A;\nuse C\\D;\nnamespace B;\nuse C\\E;\n",
    );
}

#[test]
fn imports_no_name_twice() {
    // blink imports a second Foo
    assert_keeps(
        &GlobalNamespaceImport::default(),
        "<?php\nnamespace A;\nuse B\\{Foo, Bar};\nuse C as Baz;\nnew \\Foo(new \\Baz);\n",
    );
    assert_keeps(
        &GlobalNamespaceImport::default(),
        "<?php\nnamespace A;\nuse Foo, B\\C;\nnew \\Foo;\n",
    );
    // there is no "use int;"
    assert_keeps(
        &GlobalNamespaceImport::default(),
        "<?php\nnamespace A;\n/** @param \\int $a */\nfunction a($a) {}\n",
    );
}

#[test]
fn keeps_relative_names() {
    // blink writes "namespaceFoo::a()"
    assert_keeps(
        &FullyQualifiedStrictTypes::default(),
        "<?php\nuse A\\Foo;\nnamespace\\Foo::a();\n",
    );
}

#[test]
fn parameters_of_magic_methods_keep_the_type_php_wants() {
    let members = |first: &str, second: &str| {
        format!(
            "<?php\nclass A {{\n/**\n * @param TKey $name\n * @param array $arguments\n */\nfunction __call({first}$name, {second}$arguments) {{}}\n}}\n"
        )
    };
    assert_fixes(
        &PhpdocToParamType::default(),
        &members("", ""),
        &members("", "array "),
    );
}
