//! Code that blink breaks, or gives another meaning.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::{
    CommentToPhpdoc, HeredocIndentation, PhpUnitAttributes, PhpUnitDedicateAssert,
    PhpUnitDedicateAssertInternalType, PhpUnitExpectation, PhpUnitNoExpectationAnnotation,
    PhpUnitTestAnnotation, PhpdocSummary, PhpdocTagNoNamedArguments,
};
use ecs_rust::stream::Stream;

fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    let mut s = Stream::from_source(src.as_bytes());
    let changed = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    assert_eq!(String::from_utf8(s.render()).unwrap(), want, "{}", f.name());
    assert_eq!(changed, src != want, "{}", f.name());
}

fn assert_keeps(f: &dyn Fixer, src: &str) {
    assert_fixes(f, src, src);
}

/// The members in a test class.
fn test_class(members: &str) -> String {
    format!("<?php\nclass FooTest extends TestCase\n{{\n{members}\n}}\n")
}

fn assert_fixes_class(f: &dyn Fixer, members: &str, want: &str) {
    assert_fixes(f, &test_class(members), &test_class(want));
}

fn assert_keeps_class(f: &dyn Fixer, members: &str) {
    assert_fixes_class(f, members, members);
}

#[test]
fn heredoc_indentation_does_not_mix_tabs_and_spaces() {
    assert_keeps(
        &HeredocIndentation::default(),
        "<?php\nif ($a) {\n\t$a = <<<A\n\tb\n\tA;\n}\n",
    );
}

#[test]
fn heredoc_indentation_only_indents_after_line_breaks() {
    assert_fixes(
        &HeredocIndentation::default(),
        "<?php\n$a = <<<A\na\x0cb\u{2028}c\r\nd\n\n{$a}\nA;\n",
        "<?php\n$a = <<<A\n    a\x0cb\u{2028}c\r\n    d\n\n    {$a}\n    A;\n",
    );
}

#[test]
fn comment_to_phpdoc_keeps_the_end_of_a_comment_in_a_line_comment() {
    assert_keeps(
        &CommentToPhpdoc::default(),
        "<?php\nfoo();\n// @var a */ b\n$a = 1;\n",
    );
}

#[test]
fn phpdoc_summary_keeps_windows_line_breaks() {
    assert_fixes(
        &PhpdocSummary,
        "<?php\r\n/**\r\n * Foo\r\n */\r\nclass A {}\r\n",
        "<?php\r\n/**\r\n * Foo.\r\n */\r\nclass A {}\r\n",
    );
}

#[test]
fn phpdoc_tag_no_named_arguments_skips_anonymous_classes() {
    assert_keeps(
        &PhpdocTagNoNamedArguments::default(),
        "<?php\n$a = new class {};\n",
    );
}

#[test]
fn dedicate_assert_keeps_arguments_that_the_assertion_does_not_have() {
    let members = "function testA() {
        $this->assertSame(5, count($a, COUNT_RECURSIVE));
        $this->assertTrue(is_null(value: $a));
        $this->assertTrue(str_contains(needle: 'a', haystack: $b));
    }";
    assert_keeps_class(&PhpUnitDedicateAssert::default(), members);
}

#[test]
fn expectation_only_splits_statements() {
    let members = "function testA() {
        if ($a) $this->setExpectedException(A::class, 'b');
        $a and $this->setExpectedException(A::class, 'b');
        $this->setExpectedException(...$a, ...$b);
    }";
    assert_keeps_class(&PhpUnitExpectation::default(), members);
}

#[test]
fn no_expectation_annotation_needs_valid_values() {
    for doc in [
        "/** @expectedException */",
        "/**\n * @expectedException Foo if bar\n */",
        "/**\n * @expectedException Foo\n * @expectedExceptionCode 1 or 2\n */",
        "/**\n * Text.\n * @expectedException Foo */",
    ] {
        let members = format!("{doc}\npublic function testA() {{}}");
        assert_keeps_class(&PhpUnitNoExpectationAnnotation::default(), &members);
    }
}

#[test]
fn test_annotation_keeps_methods_it_can_not_rename() {
    for members in [
        "/** @test */\nfunction foo() {}\nfunction testFoo() {}",
        "/** @test */\nfunction foo() {}\nfunction bar() { $this->foo(); }",
        "/** @testWith [1] */\nfunction foo() {}",
    ] {
        let mut s = Stream::from_source(test_class(members).as_bytes());
        PhpUnitTestAnnotation::default().fix(&mut s);
        let got = String::from_utf8(s.render()).unwrap();
        assert!(got.contains("function foo()"), "{got}");
    }
}

#[test]
fn test_annotation_updates_depends_of_renamed_methods_only() {
    assert_fixes_class(
        &PhpUnitTestAnnotation::default(),
        "/** @test */\nfunction a() {}\nfunction b() {}\n/**\n * @depends a\n * @depends b\n * @depends Foo::c\n */\nfunction testD() {}",
        "/** */\nfunction testA() {}\nfunction b() {}\n/**\n * @depends testA\n * @depends b\n * @depends Foo::c\n */\nfunction testD() {}",
    );
}

#[test]
fn attributes_need_a_method_or_class() {
    assert_keeps_class(
        &PhpUnitAttributes::default(),
        "function testA() {\n/** @group a */\n$a = 1;\n}",
    );
}

#[test]
fn attributes_hold_valid_code() {
    assert_fixes_class(
        &PhpUnitAttributes::default(),
        "/**\n * @testWith [\"a\\\\b\", \"it's\"]\n * @group a\\\n * @backupGlobals maybe\n * @depends Foo,Bar::baz\n */public function testA() {}",
        "/**\n * @backupGlobals maybe\n * @depends Foo,Bar::baz\n */#[\\PHPUnit\\Framework\\Attributes\\TestWithJson('[\"a\\\\\\b\", \"it\\'s\"]')]#[\\PHPUnit\\Framework\\Attributes\\Group('a\\\\')]public function testA() {}",
    );
}

#[test]
fn attributes_know_grouped_imports() {
    assert_fixes(
        &PhpUnitAttributes::default(),
        "<?php\nuse PHPUnit\\Framework\\Attributes\\{Group, Test};\nclass ATest extends TestCase {\n/**\n * @test\n */\n#[Test]\nfunction a() {}\n}\n",
        "<?php\nuse PHPUnit\\Framework\\Attributes\\{Group, Test};\nclass ATest extends TestCase {\n/**\n */\n#[Test]\nfunction a() {}\n}\n",
    );
}

#[test]
fn attributes_of_methods_of_other_classes() {
    assert_fixes_class(
        &PhpUnitAttributes::default(),
        "/**\n * @depends clone Foo::bar\n */\nfunction testA() {}",
        "/**\n */\n#[\\PHPUnit\\Framework\\Attributes\\DependsExternalUsingDeepClone(Foo::class, 'bar')]\nfunction testA() {}",
    );
}

#[test]
fn attributes_of_readonly_classes() {
    assert_fixes(
        &PhpUnitAttributes::default(),
        "<?php\n/**\n * @small\n */\nreadonly class ATest extends TestCase {}\n",
        "<?php\n/**\n */\n#[\\PHPUnit\\Framework\\Attributes\\Small]\nreadonly class ATest extends TestCase {}\n",
    );
}

#[test]
fn test_class_nested_in_another() {
    let call = "$this->assertInternalType('array', $a);";
    let fixed = "$this->assertIsArray($a);";
    let src = |call: &str| {
        format!(
            "<?php class ATest extends TestCase {{ function testA() {{ {call} \
             class BTest extends TestCase {{ function testB() {{ {call} {call} {call} }} }} }} }}"
        )
    };
    assert_fixes(&PhpUnitDedicateAssertInternalType, &src(call), &src(fixed));
}
