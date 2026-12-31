//! The sniffs that only report, with the errors that ECS itself gives.

use std::path::Path;

use ecs_rust::config;
use ecs_rust::fixer::Fixer;
use ecs_rust::rules::*;
use ecs_rust::runner::find_errors;

/// The line and the code of each error.
fn found(f: impl Fixer + 'static, src: &str) -> Vec<(usize, String)> {
    let errors = find_errors(&[Box::new(f)], src.as_bytes(), Path::new("a.php"));
    let code = |checker: &str| checker.rsplit('.').next().unwrap().to_string();
    errors.iter().map(|e| (e.line, code(&e.checker))).collect()
}

fn assert_finds(f: impl Fixer + 'static, src: &str, want: &[(usize, &str)]) {
    let want: Vec<_> = want.iter().map(|&(l, c)| (l, c.to_string())).collect();
    assert_eq!(found(f, src), want);
}

fn messages(f: impl Fixer + 'static, src: &str) -> Vec<String> {
    let errors = find_errors(&[Box::new(f)], src.as_bytes(), Path::new("a.php"));
    errors.into_iter().map(|e| e.message).collect()
}

#[test]
fn run_only_when_a_config_lists_them() {
    assert!(config::default_fixers().iter().all(|f| !f.is_report_only()));
    let json =
        r#"{"rules": ["PHP_CodeSniffer\\Standards\\Generic\\Sniffs\\Commenting\\TodoSniff"]}"#;
    let errors = find_errors(
        &config::fixers(json).unwrap(),
        b"<?php\n// TODO: a\n",
        Path::new("a.php"),
    );
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].line, 2);
    assert_eq!(errors[0].message, "Comment refers to a TODO task \"a\"");
    assert_eq!(
        errors[0].checker,
        r"PHP_CodeSniffer\Standards\Generic\Sniffs\Commenting\TodoSniff.TaskFound"
    );
}

#[test]
fn source_url() {
    assert_eq!(
        Psr12ClosingBraceSniff.source_url(),
        "https://github.com/PHPCSStandards/PHP_CodeSniffer/blob/4.x/src/Standards/PSR12/Sniffs/Classes/ClosingBraceSniff.php"
    );
}

#[test]
fn errors_come_by_line() {
    let src = b"<?php\n// FIXME\n// TODO\n// FIXME\n";
    let errors = find_errors(
        &[Box::new(TodoSniff), Box::new(FixmeSniff)],
        src,
        Path::new("a.php"),
    );
    let lines: Vec<_> = errors.iter().map(|e| e.line).collect();
    assert_eq!(lines, [2, 3, 4]);
}

#[test]
fn tasks() {
    let src =
        "<?php\n# todo\n/** @todo [later] - x */\n// todos, mytodo\n/* a\n * TODO: b (c). */\n";
    let want = [
        "Comment refers to a TODO task",
        "Comment refers to a TODO task",
        "Comment refers to a TODO task \"b (c). */\"",
    ];
    assert_eq!(messages(TodoSniff, src), want);
    assert_finds(FixmeSniff, "<?php\n// FIXME a\n", &[(2, "TaskFound")]);
}

#[test]
fn one_per_file() {
    let src = "<?php\nclass A {}\ninterface B {}\ntrait C {}\nnew class {};\nclass D {}\ninterface E {}\ntrait F {}\n";
    assert_finds(OneClassPerFileSniff, src, &[(6, "MultipleFound")]);
    assert_finds(OneInterfacePerFileSniff, src, &[(7, "MultipleFound")]);
    assert_finds(OneTraitPerFileSniff, src, &[(8, "MultipleFound")]);
    assert_eq!(found(OneObjectStructurePerFileSniff, src).len(), 5);
}

#[test]
fn name_suffixes() {
    let src = "<?php\ninterface A {}\ninterface BInterface {}\ntrait C {}\ntrait DTrait {}\n";
    let want = "Interface names must be suffixed with \"Interface\"; found \"A\"";
    assert_eq!(messages(InterfaceNameSuffixSniff, src), [want]);
    assert_finds(TraitNameSuffixSniff, src, &[(4, "Missing")]);
}

#[test]
fn disallow_inline_if() {
    let src = "<?php\n$a = $b ? 1 : 2;\n$a = $b ?: 2;\nfunction c(?int $d) {}\n$a = $b ? __DIR__ . 'c' : 1;\n";
    let want = &[(2, "Found"), (3, "Found"), (5, "Found")];
    assert_finds(DisallowInlineIfSniff, src, want);
}

#[test]
fn inline_if_before_a_name() {
    let src = r#"<?php
class A
{
    const ?B C = null;
    public ?B $d;
    public static ?B $e;
    function f(?B $g, #[H] ?B $i): ?B
    {
        $j = fn (?B $k): ?B => $k;
        $l = $g ? B . 'm' : $g;
        return $l.($g ? DIRECTORY_SEPARATOR.$l : $l);
    }
    function n($o)
    {
        return static::p($o ? B.$o : $o);
    }
}
"#;
    let want = &[(10, "Found"), (11, "Found"), (15, "Found")];
    assert_finds(DisallowInlineIfSniff, src, want);
}

#[test]
fn method_scope() {
    let src = "<?php\nclass A {\n    static function b() {}\n    final public static function c() {}\n}\nfunction d() {}\n";
    let want = "Visibility must be declared on method \"b\"";
    assert_eq!(messages(MethodScopeSniff, src), [want]);
}

#[test]
fn operators() {
    let src = "<?php\n$a = $b and $c;\nif ($a && $b OR $c) {}\n";
    let want = &[(2, "NotAllowed"), (3, "NotAllowed")];
    assert_finds(ValidLogicalOperatorsSniff, src, want);
    assert_finds(DisallowBooleanStatementSniff, src, &[(2, "Found")]);
}

#[test]
fn empty_blocks() {
    let src = "<?php\ntry {\n    a();\n} catch (B $c) {\n} catch (D $e) {\n    // why\n} finally {\n}\nif ($a) { b(); } else {}\n";
    assert_finds(EmptyCatchCommentSniff, src, &[(4, "Missing")]);
    let want = &[
        (4, "DetectedCatch"),
        (5, "DetectedCatch"),
        (7, "DetectedFinally"),
        (9, "DetectedElse"),
    ];
    assert_finds(EmptyStatementSniff, src, want);
}

#[test]
fn tags() {
    let src = "#!/usr/bin/php\n<?php\na();\n?>\nb\n<?php\n";
    assert_finds(ClosingPhpTagSniff, src, &[(6, "NotFound")]);
    assert_finds(InlineHtmlSniff, src, &[(5, "Found")]);
    assert_finds(InlineHtmlSniff, "#!/usr/bin/php\n<?php\n", &[]);
}

#[test]
fn cyclomatic_complexity() {
    let body = |n| {
        format!(
            "<?php\nfunction a() {{ {} }}\n",
            "if ($a ?? 1) {} ".repeat(n)
        )
    };
    assert_finds(CyclomaticComplexitySniff::default(), &body(9), &[]);
    let want = "Function's cyclomatic complexity (21) exceeds allowed maximum of 20";
    assert_eq!(
        messages(CyclomaticComplexitySniff::default(), &body(10)),
        [want]
    );
}

#[test]
fn names_of_functions() {
    let src = "<?php\nfunction a_b() {}\nfunction __c() {}\nfunction __autoload() {}\nclass D {\n    private function e() {}\n    public function _f() {}\n    function g_h() {}\n    public function __get($a) {}\n    function __soapCall() {}\n    protected function aBC() {}\n}\n";
    let want = &[
        (2, "NotCamelCaps"),
        (3, "DoubleUnderscore"),
        (4, "DoubleUnderscore"),
        (6, "PrivateNoUnderscore"),
        (7, "PublicUnderscore"),
        (8, "NotCamelCaps"),
        (10, "MethodDoubleUnderscore"),
    ];
    assert_finds(SquizValidFunctionNameSniff, src, want);
    assert_finds(CamelCapsMethodNameSniff, src, &[(8, "NotCamelCaps")]);
    let want = &[
        (2, "NotCamelCaps"),
        (3, "FunctionDoubleUnderscore"),
        (8, "NotCamelCaps"),
        (11, "ScopeNotCamelCaps"),
    ];
    assert_finds(CamelCapsFunctionNameSniff::default(), src, want);
}

#[test]
fn disallow_request_superglobal() {
    let src = "<?php\n$a = $_REQUEST['b'];\n$a = \"$_REQUEST[b]\";\n";
    assert_finds(DisallowRequestSuperglobalSniff, src, &[(2, "Found")]);
}

#[test]
fn function_duplicate_argument() {
    let src = "<?php\nfunction a($b, $c,\n    $b) {}\n";
    let want = "Variable \"$b\" appears more than once in function declaration";
    assert_eq!(messages(FunctionDuplicateArgumentSniff, src), [want]);
    assert_finds(FunctionDuplicateArgumentSniff, src, &[(3, "Found")]);
}

#[test]
fn backtick_operator() {
    let src = "<?php\n`a $b\n    c`;\n\"`\";\n'`d`';\n\"\n`e`\";\n";
    assert_finds(BacktickOperatorSniff, src, &[(2, "Found"), (3, "Found")]);
}

#[test]
fn disallow_comparison_assignment() {
    let src = "<?php\n$a = $b == 1;\n$a = !$b;\n$a = b($c == 1);\n$a = [$b == 1];\nfunction c($d = 1 > 2) {}\n$a = $b ?? 1;\n$a = $b ? 1 : 2;\n";
    let want = &[
        (2, "AssignedComparison"),
        (3, "AssignedBool"),
        (5, "AssignedComparison"),
        (8, "AssignedComparison"),
    ];
    assert_finds(DisallowComparisonAssignmentSniff, src, want);
}

#[test]
fn closing_brace() {
    let src = "<?php\nclass A {\n    function b() {} // c\n}\nfunction d() {} e();\n$f = function () {};\n";
    let want = &[(3, "StatementAfter"), (5, "StatementAfter")];
    assert_finds(Psr12ClosingBraceSniff, src, want);
}

#[test]
fn static_this_usage() {
    let src = "<?php\nclass A {\n    static function b() {\n        $this->c();\n        new class($this) { function d() { $this; } };\n    }\n    function e() { $this; }\n}\n$f = static function () {\n    $this;\n};\n";
    let want = [
        "Usage of \"$this\" in a static method will cause runtime errors",
        "Usage of \"$this\" in a static method will cause runtime errors",
        "Usage of \"$this\" in a static closure will cause runtime errors",
    ];
    assert_eq!(messages(StaticThisUsageSniff, src), want);
}

#[test]
fn class_comment() {
    let src = "<?php\nclass A {}\n\n/* b */\nclass B {}\n\n/** c */\n\nclass C {}\n\n/** d */\n#[D]\nfinal class D {}\n";
    let want = &[(2, "Missing"), (5, "WrongStyle"), (7, "SpacingAfter")];
    assert_finds(SquizClassCommentSniff, src, want);
}

#[test]
fn psr1_class_declaration() {
    let src = "<?php\ninterface A {}\nenum B {}\n";
    let want = &[
        (2, "MissingNamespace"),
        (3, "MultipleClasses"),
        (3, "MissingNamespace"),
    ];
    assert_finds(Psr1ClassDeclarationSniff, src, want);
    assert_finds(
        Psr1ClassDeclarationSniff,
        "<?php\nnamespace A;\nclass B {}\n",
        &[],
    );
}

#[test]
fn disallow_size_functions_in_loops() {
    let src = "<?php\nwhile ($a < count($b) && $c->count()) {}\nfor ($i = strlen($a); $i < \\strlen($a); $i += sizeof($a)) {}\n";
    let want = &[(2, "Found"), (3, "Found")];
    assert_finds(DisallowSizeFunctionsInLoopsSniff, src, want);
}

#[test]
fn object_instantiation() {
    let src = "<?php\nnew A;\n$a = new A;\nb(new A);\nreturn $a ?? new A;\nthrow new A;\n";
    let want = &[(2, "NotAssigned"), (4, "NotAssigned")];
    assert_finds(ObjectInstantiationSniff, src, want);
}

#[test]
fn subversion_properties() {
    let dir = std::env::temp_dir().join(format!("ecs-rust-svn-{}", std::process::id()));
    std::fs::create_dir_all(dir.join(".svn/props")).unwrap();
    let props = "K 12\nsvn:keywords\nV 6\nAuthor\nK 7\nsvn:foo\nV 3\nbar\nEND\n";
    std::fs::write(dir.join(".svn/props/a.php.svn-work"), props).unwrap();
    let errors = find_errors(
        &[Box::new(SubversionPropertiesSniff)],
        b"\n<?php\necho 1;\n",
        &dir.join("a.php"),
    );
    let _ = std::fs::remove_dir_all(&dir);
    let found: Vec<_> = errors
        .iter()
        .map(|e| (e.line, e.message.as_str()))
        .collect();
    assert_eq!(
        found,
        [
            (
                2,
                "Subversion property \"svn:keywords\" = \"Author\" does not match \"Author Id Revision\""
            ),
            (2, "Unexpected Subversion property \"svn:foo\" = \"bar\""),
            (
                2,
                "Missing Subversion property \"svn:eol-style\" = \"native\""
            ),
        ]
    );
    assert_finds(SubversionPropertiesSniff, "<?php\necho 1;\n", &[]);
}

#[test]
fn sniffs_whose_warnings_ecs_drops() {
    let src = "<?php\nfunction a() { goto b; b: eval('1'); @c(); for (;$i < count($a);) {} ; ; }\nif (true) {} elseif (false) {}\n";
    let fixers: Vec<Box<dyn Fixer>> = vec![
        Box::new(DuplicateClassNameSniff),
        Box::new(EmptyPhpStatementSniff),
        Box::new(ForLoopShouldBeWhileLoopSniff),
        Box::new(ForLoopWithTestFunctionCallSniff),
        Box::new(JumbledIncrementerSniff),
        Box::new(UnconditionalIfStatementSniff),
        Box::new(UnnecessaryFinalModifierSniff),
        Box::new(UselessOverridingMethodSniff),
        Box::new(MultipleStatementAlignmentSniff),
        Box::new(DiscourageGotoSniff),
        Box::new(NoSilencedErrorsSniff::default()),
        Box::new(RequireStrictTypesSniff),
        Box::new(UnnecessaryHeredocSniff),
        Box::new(ConstantVisibilitySniff),
        Box::new(SideEffectsSniff),
        Box::new(Psr2ElseIfDeclarationSniff),
        Box::new(GlobalFunctionSniff),
        Box::new(DiscouragedFunctionsSniff::default()),
        Box::new(EvalSniff),
        Box::new(NonExecutableCodeSniff),
        Box::new(ClassConstantVisibility::default()),
    ];
    assert!(find_errors(&fixers, src.as_bytes(), Path::new("a.php")).is_empty());
}

#[test]
fn inline_if_is_no_nullable_return_type() {
    let src = r#"<?php
class A
{
    public static function b(): ?static
    {
        return $c ? null === $d : $e;
    }
}
$f = function () use ($g): ?static {};
"#;
    assert_finds(DisallowInlineIfSniff, src, &[(6, "Found")]);
}

#[test]
fn boolean_statement_within_a_construct() {
    let src = r#"<?php
exit($a > 0 || $b > 0 ? 1 : 0);
die($a && $b);
$c = empty($a && $b);
$c = array($a && $b);
$c = isset($a[$b && $c]);
eval($a && $b);
unset($a[$b || $c]);
$c = [$a && $b];
$c = foo($a && $b);
"#;
    let want = &[(9, "Found"), (10, "Found")];
    assert_finds(DisallowBooleanStatementSniff, src, want);
}
