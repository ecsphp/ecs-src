//! Cases of the PHP_CodeSniffer sniffs about the layout of declarations, calls,
//! control structures and doc comments, also where blink breaks the code.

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
fn operator_bracket() {
    let f = &OperatorBracketSniff;
    assert_fixes(f, "<?php $a = $b + 1;", "<?php $a = ($b + 1);");
    assert_fixes(f, "<?php foo($a ?? 1, $b);", "<?php foo(($a ?? 1), $b);");
    assert_keeps(f, "<?php $a = -1; $b = &$c; function a(int|null $d) {}");
    // blink writes "($a ?? $b ??) null"
    assert_keeps(f, "<?php $a = $b['c'] ?? $d['e'] ?? null;");
    // and these, which do something else
    assert_keeps(f, "<?php $a = $b ?? c() . 'd';");
    assert_keeps(f, "<?php $a = @b($c) ?? d($c);");
    assert_keeps(f, "<?php $a = $b[($c + $d)++];");
}

#[test]
fn fully_qualified_global_functions() {
    let f = &FullyQualifiedGlobalFunctions::default();
    assert_fixes(
        f,
        "<?php\nnamespace A;\nstrlen($a);\narray_map(trim(...), $b);\n",
        "<?php\nnamespace A;\n\\strlen($a);\n\\array_map(\\trim(...), $b);\n",
    );
    assert_keeps(f, "<?php\nstrlen($a);\n");
    assert_keeps(
        f,
        "<?php\nnamespace A;\nuse function B\\c;\nc();\n$a->d(); new E(); F::g();\n",
    );
    // blink adds a "\" here too
    assert_keeps(f, "<?php\nnamespace A;\nfunction b() {}\nb();\n");
    assert_keeps(f, "<?php\nnamespace A;\neval('1;');\nexit(1);\n");
}

#[test]
fn pear_function_call_signature() {
    let f = &PearFunctionCallSignatureSniff::default();
    assert_fixes(
        f,
        "<?php\nfoo ( $a ) ;\nbar($a,\n  $b);\n",
        "<?php\nfoo($a);\nbar(\n    $a,\n    $b\n);\n",
    );
    // blink indents the end of the heredoc only, which PHP rejects
    assert_fixes(
        f,
        "<?php\nfoo(\n  <<<'A'\n  text\n  A\n);\n",
        "<?php\nfoo(\n    <<<'A'\n  text\n  A\n);\n",
    );
    // and the second line of the string
    assert_fixes(
        f,
        "<?php\nfoo(\nfunction () {\n    return 'a\nb' . 'c';\n}\n);\n",
        "<?php\nfoo(\n    function () {\n        return 'a\nb' . 'c';\n    }\n);\n",
    );
}

#[test]
fn psr2_function_call_signature() {
    let f = &Psr2FunctionCallSignatureSniff::default();
    assert_fixes(
        f,
        "<?php\nfoo($a,\n    $b, $c);\n",
        "<?php\nfoo(\n    $a,\n    $b,\n    $c\n);\n",
    );
    assert_keeps(f, "<?php\nfoo($a, [\n    1,\n]);\n");
}

#[test]
fn object_operator_indent() {
    assert_fixes(
        &ObjectOperatorIndentSniff::default(),
        "<?php\n$a = $b\n  ->c()->\n      d()\n        ->e();\n",
        "<?php\n$a = $b\n    ->c()\n    ->d()\n    ->e();\n",
    );
}

#[test]
fn scope_closing_brace() {
    let src = "<?php\nfunction a()\n{\n    return 1;}\n";
    let want = "<?php\nfunction a()\n{\n    return 1;\n}\n";
    assert_fixes(&PearScopeClosingBraceSniff::default(), src, want);
    assert_fixes(&SquizScopeClosingBraceSniff, src, want);
}

#[test]
fn function_declaration() {
    assert_fixes(
        &PearFunctionDeclarationSniff::default(),
        "<?php\nfunction  a ($b,\n  $c) {\n}\n",
        "<?php\nfunction a($b,\n    $c\n) {\n}\n",
    );
    assert_fixes(
        &MultiLineFunctionDeclarationSniff::default(),
        "<?php\nfunction a(\n  $b, $c)\n{\n}\n",
        "<?php\nfunction a(\n    $b,\n    $c\n) {\n}\n",
    );
    assert_fixes(
        &FunctionDeclarationArgumentSpacingSniff::default(),
        "<?php function a( int  $b = 1 ,$c ) {}",
        "<?php function a(int $b=1, $c) {}",
    );
    assert_fixes(
        &FunctionSpacingSniff::default(),
        "<?php\nclass A\n{\n    function a() {}\n    function b() {}\n}\n",
        "<?php\nclass A\n{\n\n\n    function a() {}\n\n\n    function b() {}\n\n\n}\n",
    );
}

#[test]
fn class_declaration() {
    let want = "<?php\nclass A extends B\n{\n}\n";
    assert_fixes(
        &PearClassDeclarationSniff,
        "<?php\nclass A extends B {\n}\n",
        want,
    );
    let src = "<?php\nclass  A  extends  B {\n}\n";
    assert_fixes(&Psr2ClassDeclarationSniff::default(), src, want);
    assert_fixes(
        &SquizClassDeclarationSniff::default(),
        "<?php\n  class A\n{\n  }\n$a = 1;\n",
        "<?php\nclass A\n{\n}\n\n$a = 1;\n",
    );
    assert_fixes(
        &AnonClassDeclarationSniff::default(),
        "<?php\n$a = new class( $b ,$c ) extends D {\n};\n",
        "<?php\n$a = new class ($b, $c) extends D {\n};\n",
    );
}

#[test]
fn member_var_spacing() {
    assert_fixes(
        &MemberVarSpacingSniff::default(),
        "<?php\nclass A\n{\n    public $a;\n    /** @var int */\n\n    public $b;\n}\n",
        "<?php\nclass A\n{\n\n    public $a;\n\n    /** @var int */\n    public $b;\n}\n",
    );
}

#[test]
fn control_structure_spacing() {
    assert_fixes(
        &Psr2ControlStructureSpacingSniff::default(),
        "<?php if ( $a ) {}",
        "<?php if ($a) {}",
    );
    assert_fixes(
        &Psr12ControlStructureSpacingSniff::default(),
        "<?php\nif ($a\n  && $b) {\n}\n",
        "<?php\nif (\n    $a\n    && $b\n) {\n}\n",
    );
    assert_fixes(
        &SquizControlStructureSpacingSniff,
        "<?php\nif ( $a ) {\n\n    b();\n\n}\nc();\n",
        "<?php\nif ($a) {\n    b();\n}\n\nc();\n",
    );
    assert_fixes(
        &MultiLineConditionSniff::default(),
        "<?php\nif ($a\n  && $b) {\n}\n",
        "<?php\nif ($a\n    && $b\n) {\n}\n",
    );
}

#[test]
fn switch_declaration() {
    assert_fixes(
        &SquizSwitchDeclarationSniff::default(),
        "<?php\nswitch ($a) {\ncase  1 :\n    b();\n    break;\ndefault:\n    c();\n    break;\n}\n",
        "<?php\nswitch ($a) {\n    case 1:\n    b();\n    break;\n\n    default:\n    c();\n    break;\n}\n",
    );
}

#[test]
fn array_indent() {
    assert_fixes(
        &ArrayIndentSniff::default(),
        "<?php\n$a = [\n  'b' => 1,\n      'c' => [\n    2,\n  ],];\n",
        "<?php\n$a = [\n    'b' => 1,\n    'c' => [\n        2,\n    ],\n];\n",
    );
    // blink leaves the first "]"
    assert_fixes(
        &ArrayIndentSniff::default(),
        "<?php\n$a = [['b' =>\n  1]];\n",
        "<?php\n$a = [['b' =>\n  1\n]\n];\n",
    );
}

#[test]
fn file_header() {
    assert_fixes(
        &FileHeaderSniff,
        "<?php\ndeclare(strict_types=1);\nnamespace A;\nuse B;\n\nuse C;\nfoo();\n",
        "<?php\n\ndeclare(strict_types=1);\n\nnamespace A;\n\nuse B;\nuse C;\n\nfoo();\n",
    );
    assert_keeps(&FileHeaderSniff, "<?php\n\n$a = 1;\n");
}

#[test]
fn disallow_space_indent() {
    assert_fixes(
        &DisallowSpaceIndentSniff,
        "<?php\n    $a = 1;\n      $b = '\n    c';\n",
        "<?php\n\t$a = 1;\n\t  $b = '\n    c';\n",
    );
}

#[test]
fn embedded_php() {
    let f = &EmbeddedPhpSniff;
    assert_fixes(f, "<b><?php  echo 1 ?></b>\n", "<b><?php echo 1; ?></b>\n");
    assert_fixes(f, "<b><?php ?></b>\n", "<b></b>\n");
    assert_keeps(f, "<?php\necho 1;\n");
}

#[test]
fn doc_comments() {
    assert_fixes(
        &DocCommentSniff,
        "<?php\n/** Foo.\n * @param int $a\n * @return int */\n",
        "<?php\n/**\n * Foo.\n *\n * @param  int $a\n * @return int \n*/\n",
    );
    assert_fixes(
        &BlockCommentSniff,
        "<?php\n\n/*\nFoo\nbar\n*/\n$a = 1;\n",
        "<?php\n\n/*\n    Foo\n    bar\n*/\n$a = 1;\n",
    );
    assert_fixes(
        &PearFunctionCommentSniff::default(),
        "<?php\n/**\n * @param int $a Foo\n * @param string $bcd Bar\n */\n\nfunction a($a, $bcd) {}\n",
        "<?php\n/**\n * @param int    $a   Foo\n * @param string $bcd Bar\n */\nfunction a($a, $bcd) {}\n",
    );
    assert_fixes(
        &SquizFunctionCommentSniff::default(),
        "<?php\n/**\n * @param int $a Foo\n * @return bool|null\n */\nfunction a($a) {}\n",
        "<?php\n/**\n * @param integer $a Foo\n * @return boolean|null\n */\nfunction a($a) {}\n",
    );
    assert_fixes(
        &VariableCommentSniff,
        "<?php\nclass A\n{\n    /** @var int */\n    public $a;\n}\n",
        "<?php\nclass A\n{\n    /** @var integer */\n    public $a;\n}\n",
    );
}
