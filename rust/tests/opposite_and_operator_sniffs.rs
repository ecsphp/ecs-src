//! Cases of the sniffs that undo a default rule, and of those about operators,
//! also where they differ from blink, which breaks the code there.

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::*;
use ecs_rust::stream::Stream;

fn fix(f: &dyn Fixer, src: &str) -> String {
    let mut s = Stream::from_source(src.as_bytes());
    let _ = f.is_candidate(&s) && f.fix(&mut s);
    s.clear_empty_tokens();
    String::from_utf8(s.render()).unwrap()
}

fn assert_fixes(f: &dyn Fixer, src: &str, want: &str) {
    assert_eq!(fix(f, src), want);
    assert_eq!(fix(f, want), want, "a second run changes the result");
}

fn assert_keeps(f: &dyn Fixer, src: &str) {
    assert_eq!(fix(f, src), src);
}

#[test]
fn disallow_short_array_syntax() {
    let f = &DisallowShortArraySyntaxSniff;
    assert_fixes(f, "<?php $a = [1, [2]];", "<?php $a = array(1, array(2));");
    assert_keeps(f, "<?php $a[1] = $b[$c];");
    // "array($a) = $b" is no PHP
    assert_fixes(
        f,
        "<?php [$a, [$b]] = [1, [2]];",
        "<?php [$a, [$b]] = array(1, array(2));",
    );
    assert_keeps(f, "<?php foreach ($a as [$b, $c]) {}");
}

#[test]
fn upper_case_constant() {
    let f = &UpperCaseConstantSniff;
    assert_fixes(
        f,
        "<?php $a = [true, False, null];",
        "<?php $a = [TRUE, FALSE, NULL];",
    );
    assert_keeps(f, "<?php $a->null = A::true;");
}

#[test]
fn end_file_no_newline() {
    let f = &EndFileNoNewlineSniff;
    assert_fixes(f, "<?php foo();\n\n", "<?php foo();");
    assert_keeps(f, "<?php foo();");
    assert_keeps(f, "<?php __halt_compiler(); data\n");
}

#[test]
fn opening_brace_same_line() {
    let f = &OpeningBraceSameLineSniff;
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    public $a;\n}\n",
        "<?php\nclass A {\n\n    public $a;\n}\n",
    );
    assert_fixes(f, "<?php\nclass A{\n}\n", "<?php\nclass A {\n}\n");
    assert_keeps(f, "<?php\nclass A {}\n");
    // the brace would become a part of the comment
    assert_keeps(f, "<?php\nclass A // b\n{\n}\n");
}

#[test]
fn opening_function_brace() {
    let same_line = "<?php\nfunction a() {\n    return 1;\n}\n";
    let next_line = "<?php\nfunction a()\n{\n    return 1;\n}\n";
    assert_fixes(
        &OpeningFunctionBraceKernighanRitchieSniff::default(),
        next_line,
        same_line,
    );
    assert_fixes(
        &OpeningFunctionBraceBsdAllmanSniff::default(),
        same_line,
        next_line,
    );
    assert_keeps(
        &OpeningFunctionBraceBsdAllmanSniff::default(),
        "<?php\n$a = function () {\n};\n",
    );
}

#[test]
fn arbitrary_parentheses_spacing() {
    let f = &ArbitraryParenthesesSpacingSniff::default();
    assert_fixes(f, "<?php $a = ( $b + 1 ) * 2;", "<?php $a = ($b + 1) * 2;");
    assert_keeps(f, "<?php foo( $a );");
}

#[test]
fn psr12_operator_spacing() {
    let f = &Psr12OperatorSpacingSniff;
    assert_fixes(
        f,
        "<?php $a=$b.$c&&$d?1:2;",
        "<?php $a = $b . $c && $d ? 1 : 2;",
    );
    assert_fixes(
        f,
        "<?php try {} catch (A|B $e) {}",
        "<?php try {} catch (A | B $e) {}",
    );
    assert_keeps(f, "<?php $a = -$b; foo(&$c, ...$d);");
    assert_keeps(f, "<?php function a(int|null $a=1, ?B &$b) {}");
    assert_keeps(f, "<?php $a = $b ?: $c;");
}

#[test]
fn squiz_operator_spacing() {
    let f = &SquizOperatorSpacingSniff::default();
    assert_fixes(
        f,
        "<?php $a = $b+$c  *  2;\n$a = $b\n    === $c;",
        "<?php $a = $b + $c * 2;\n$a = $b === $c;",
    );
    // what aligns assignments stays
    assert_fixes(f, "<?php $a   =  1;", "<?php $a   = 1;");
    assert_keeps(f, "<?php declare(strict_types=1);");
    assert_keeps(f, "<?php $a = fn ($b)  =>  $b;");
    assert_keeps(f, "<?php $a = $b.$c&&$d;");
}

#[test]
fn else_if_declaration() {
    let f = &ElseIfDeclarationSniff;
    assert_fixes(
        f,
        "<?php if ($a) {} elseif ($b) {}",
        "<?php if ($a) {} else if ($b) {}",
    );
    // "else if" has no such form
    assert_keeps(f, "<?php if ($a): elseif ($b): endif;");
}

#[test]
fn object_operator_spacing() {
    let f = &ObjectOperatorSpacingSniff::default();
    assert_fixes(f, "<?php $a -> b :: c();", "<?php $a->b::c();");
    assert_fixes(f, "<?php $a\n    ->b()\n    ->c();", "<?php $a->b()->c();");
}

#[test]
fn function_closing_brace_space() {
    let f = &FunctionClosingBraceSpaceSniff;
    assert_fixes(
        f,
        "<?php\nfunction a()\n{\n    foo();\n}\n",
        "<?php\nfunction a()\n{\n    foo();\n\n}\n",
    );
    assert_fixes(
        f,
        "<?php\nfoo(function () {\n    foo();\n\n\n});\n",
        "<?php\nfoo(function () {\n    foo();\n});\n",
    );
}

#[test]
fn closing_declaration_comment() {
    let f = &ClosingDeclarationCommentSniff;
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    function b()\n    {\n    }\n}\n",
        "<?php\nclass A\n{\n    function b()\n    {\n    }//end b()\n}//end class\n",
    );
    assert_keeps(f, "<?php\n$a = function () {\n};\n$b = new class {\n};\n");
    // blink deletes the call
    assert_fixes(
        f,
        "<?php function a() {} foo();",
        "<?php function a() {}//end a()\n foo();",
    );
}

#[test]
fn long_condition_closing_comment() {
    let f = &LongConditionClosingCommentSniff::default();
    let lines = "    foo();\n".repeat(20);
    let source = format!("<?php\nif ($a) {{\n{lines}}}\n");
    let want = format!("<?php\nif ($a) {{\n{lines}}}//end if\n");
    assert_fixes(f, &source, &want);
    assert_keeps(f, "<?php\nif ($a) {\n    foo();\n}\n");
}

#[test]
fn disallow_short_ternary_operator() {
    let f = &DisallowShortTernaryOperator;
    assert_fixes(f, "<?php $a = $b ?: $c;", "<?php $a = $b ? $b : $c;");
    assert_keeps(f, "<?php $a = foo() ?: $c;");
    // only the last part of these would be in the new place
    assert_keeps(f, "<?php $a = A::$b ?: $c;");
    assert_keeps(f, "<?php $a = $d . $b ?: $c;");
}

#[test]
fn yoda_comparison() {
    let yoda = "<?php if (1 === $a && null !== $b->c && FOO == foo($d)) {}";
    let plain = "<?php if ($a === 1 && $b->c !== null && foo($d) == FOO) {}";
    assert_fixes(&RequireYodaComparison, plain, yoda);
    assert_fixes(&DisallowYodaComparison, yoda, plain);
    for f in [
        &RequireYodaComparison as &dyn Fixer,
        &DisallowYodaComparison as &dyn Fixer,
    ] {
        assert_keeps(f, "<?php $a === $b;");
        assert_keeps(f, "<?php $a === __DIR__;");
    }
    // the assignment needs the variable on its left
    assert_keeps(&DisallowYodaComparison, "<?php 1 === $a = foo();");
}

#[test]
fn yoda_comparison_keeps_strings() {
    assert_fixes(
        &RequireYodaComparison,
        "<?php foo('a\n        b') === 1;",
        "<?php 1 === foo('a\n        b');",
    );
}

#[test]
fn new_without_parentheses() {
    let f = &NewWithoutParentheses;
    assert_fixes(f, "<?php $a = new Foo();", "<?php $a = new Foo;");
    assert_keeps(f, "<?php $a = new Foo($b);");
    assert_keeps(f, "<?php $a = new Foo()->bar();");
    // blink drops the parentheses of the method call
    assert_keeps(f, "<?php $a = new ($b->getClass());");
}

#[test]
fn disallow_trailing_commas() {
    assert_fixes(
        &DisallowTrailingCommaInCall::default(),
        "<?php foo($a, ); bar(\n    $a,\n);",
        "<?php foo($a); bar(\n    $a\n);",
    );
    assert_fixes(
        &DisallowTrailingCommaInClosureUse::default(),
        "<?php $a = function () use ($b, ) {};",
        "<?php $a = function () use ($b) {};",
    );
    assert_fixes(
        &DisallowTrailingCommaInDeclaration::default(),
        "<?php function a(\n    $a,\n) {}",
        "<?php function a(\n    $a\n) {}",
    );
}

#[test]
fn disallow_numeric_literal_separator() {
    let f = &DisallowNumericLiteralSeparator;
    assert_fixes(f, "<?php $a = 1_000.5_0;", "<?php $a = 1000.50;");
}

#[test]
fn trait_use_spacing() {
    let f = &TraitUseSpacing;
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    use B;\n\n    use C;\n    public $a;\n}\n",
        "<?php\nclass A\n{\n\n    use B;\n    use C;\n\n    public $a;\n}\n",
    );
    // blink deletes the comment
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    /** @use B<C> */\n    use B;\n}\n",
        "<?php\nclass A\n{\n\n    /** @use B<C> */\n    use B;\n\n}\n",
    );
}

#[test]
fn empty_lines_around_class_braces() {
    let f = &EmptyLinesAroundClassBraces;
    assert_fixes(
        f,
        "<?php\nclass A\n{\n    public $a;\n}\n",
        "<?php\nclass A\n{\n\n    public $a;\n\n}\n",
    );
    assert_fixes(
        f,
        "<?php\nclass A\n{\n\n\n    public $a;\n\n\n}\n",
        "<?php\nclass A\n{\n\n    public $a;\n\n}\n",
    );
    assert_fixes(
        f,
        "<?php\nif (1) {\n    class A {\n    \n\n    }\n}\n",
        "<?php\nif (1) {\n    class A {\n    \n    }\n}\n",
    );
}

#[test]
fn use_spacing() {
    let f = &UseSpacing::default();
    assert_fixes(
        f,
        "<?php\nnamespace A;\nuse B;\n\nuse C;\nclass D {}\n",
        "<?php\nnamespace A;\n\nuse B;\nuse C;\n\nclass D {}\n",
    );
    // blink deletes the group
    assert_keeps(f, "<?php\n\nuse B;\nuse C\\{D, E};\nuse F;\n\nfoo();\n");
}

#[test]
fn duplicate_spaces() {
    let f = &DuplicateSpaces::default();
    assert_fixes(
        f,
        "<?php\n    $a  =   1;\n/**\n *   @param  int  $a\n */\n",
        "<?php\n    $a = 1;\n/**\n * @param int $a\n */\n",
    );
    assert_keeps(f, "<?php $a = 'b  c';");
}

#[test]
fn ordered_imports() {
    let f = &OrderedImports;
    assert_fixes(
        f,
        "<?php\nuse C;\nuse function b;\nuse A\\B;\nuse A;\n",
        "<?php\nuse A;\nuse A\\B;\nuse function b;\nuse C;\n",
    );
    // a comment stays where it is
    assert_fixes(
        f,
        "<?php\nuse B;\n// c\nuse A;\n",
        "<?php\nuse A;\n// c\nuse B;\n",
    );
}

#[test]
fn require_one_line_doc_comment() {
    let f = &RequireOneLineDocComment;
    assert_fixes(
        f,
        "<?php\n/**\n * @var int\n */\n$a = 1;",
        "<?php\n/** @var int */\n$a = 1;",
    );
    assert_keeps(f, "<?php\n/**\n * Text.\n */\n$a = 1;");
    assert_keeps(f, "<?php\n/**\n * @var int\n * @see A\n */\n$a = 1;");
}

#[test]
fn require_one_line_property_doc_comment() {
    assert_fixes(
        &RequireOneLinePropertyDocComment,
        "<?php\nclass A\n{\n    /**\n     * @var int\n     */\n    public $a;\n\n    /**\n     * @return int\n     */\n    function b() {}\n}\n",
        "<?php\nclass A\n{\n    /** @var int */\n    public $a;\n\n    /**\n     * @return int\n     */\n    function b() {}\n}\n",
    );
}

#[test]
fn null_type_hint_on_last_position() {
    let f = &NullTypeHintOnLastPosition;
    assert_fixes(
        f,
        "<?php\n/** @param null|int|array<null|string> $a */\nfoo();",
        "<?php\n/** @param int|array<string|null>|null $a */\nfoo();",
    );
    // without the parentheses, the null would be a part of the returned type
    assert_fixes(
        f,
        "<?php\n/** @var null|(callable(): int) */\n$a = 1;",
        "<?php\n/** @var (callable(): int)|null */\n$a = 1;",
    );
}

#[test]
fn opposite_rules_need_a_config() {
    let defaults = ecs_rust::config::default_fixers();
    let has = |name: &str| defaults.iter().any(|f| f.name().ends_with(name));
    assert!(has(r"\RequireYodaComparisonSniff"));
    assert!(!has(r"\DisallowYodaComparisonSniff"));
}
