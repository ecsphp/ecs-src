//! More sniffs that only report, with the errors that ECS itself gives.

use std::path::Path;

use ecs_rust::fixer::Fixer;
use ecs_rust::rules::*;
use ecs_rust::runner::find_errors;

/// The line and the code of each error in the file.
fn found_in(f: impl Fixer + 'static, path: &str, src: &[u8]) -> Vec<(usize, String)> {
    let errors = find_errors(&[Box::new(f)], src, Path::new(path));
    let code = |checker: &str| checker.rsplit('.').next().unwrap().to_string();
    errors.iter().map(|e| (e.line, code(&e.checker))).collect()
}

fn assert_finds_in(f: impl Fixer + 'static, path: &str, src: &[u8], want: &[(usize, &str)]) {
    let want: Vec<_> = want.iter().map(|&(l, c)| (l, c.to_string())).collect();
    assert_eq!(found_in(f, path, src), want);
}

fn assert_finds(f: impl Fixer + 'static, src: &str, want: &[(usize, &str)]) {
    assert_finds_in(f, "a.php", src.as_bytes(), want);
}

fn messages(f: impl Fixer + 'static, path: &str, src: &str) -> Vec<String> {
    let errors = find_errors(&[Box::new(f)], src.as_bytes(), Path::new(path));
    errors.into_iter().map(|e| e.message).collect()
}

#[test]
fn deep_nesting() {
    let nested = |levels| ["if ($a) { ".repeat(levels), "}".repeat(levels)].concat();
    let src = format!(
        "<?php\nfunction a($a) {{ {} }}\nfunction b($a) {{ {} }}\n",
        nested(11),
        nested(10)
    );
    assert_finds(NestingLevelSniff::default(), &src, &[(2, "MaxExceeded")]);
}

#[test]
fn php_sapi_name() {
    let src = r"<?php
php_sapi_name();
\php_sapi_name();
$a->php_sapi_name();
php_sapi_name_b();
";
    let want = &[(2, "FunctionFound"), (3, "FunctionFound")];
    assert_finds(SAPIUsageSniff, src, want);
}

#[test]
fn joined_strings() {
    let src = r#"<?php
$a = 'a' . 'b';
$a = "a" . "b";
$a = 'a' . "b";
$a = '?' . '>';
"#;
    let want = &[(2, "Found"), (3, "Found")];
    assert_finds(UnnecessaryStringConcatSniff::default(), src, want);
}

#[test]
fn long_lines() {
    let src = format!(
        "<?php\n$a = '{0}';\n// https://{0}\n// {1}\n",
        "a".repeat(100),
        "aaa ".repeat(30)
    );
    let want = &[(2, "MaxExceeded"), (4, "MaxExceeded")];
    assert_finds(LineLengthSniff::default(), &src, want);
}

#[test]
fn long_lines_need_an_open_tag() {
    let long = "a".repeat(120);
    assert_finds(
        LineLengthSniff::default(),
        &format!("<div>{long}</div>\n"),
        &[],
    );
    let echo = format!("<?= $a ?>\n<div>{long}</div>\n");
    assert_finds(LineLengthSniff::default(), &echo, &[]);
    let late = format!("<div>{long}</div>\n<?php $a = 1;\n");
    assert_finds(LineLengthSniff::default(), &late, &[(1, "MaxExceeded")]);
}

#[test]
fn merge_conflicts() {
    let src = r"<?php
/*
<<<<<<< HEAD
a
=======
>>>>>>> b
*/
<<<<<<< HEAD
$a = 1;
";
    let want = &[
        (3, "OpenerFound"),
        (5, "DelimiterFound"),
        (6, "CloserFound"),
        (8, "OpenerFound"),
    ];
    assert_finds(GitMergeConflictSniff, src, want);
}

#[test]
fn constants_in_lower_case() {
    let src = r#"<?php
const A = 1;
const b = 1;
define("A\\b", 1);
\define("C", 1);
$a->define("c", 1);
"#;
    let want = &[
        (3, "ClassConstantNotUpperCase"),
        (4, "ConstantNotUpperCase"),
    ];
    assert_finds(UpperCaseConstantNameSniff, src, want);
}

#[test]
fn mixed_boolean_operators() {
    let src = r"<?php
$a && $b || $c;
($a && $b) || $c;
$a && $b && $c;
$a and $b && $c;
$a && $b ? $c || $d : 1;
";
    let want = &[(2, "MissingParentheses"), (5, "MissingParentheses")];
    assert_finds(RequireExplicitBooleanOperatorPrecedenceSniff, src, want);
}

#[test]
fn assignments_in_conditions() {
    let src = r"<?php
if ($a = 1) {}
if ($a == 1) {}
while ($a = 1) {}
for ($i = 0; $i = 1; $i = 2) {}
switch ($a) { case $b = 1: }
";
    let want = &[(2, "Found"), (5, "Found"), (6, "Found")];
    assert_finds(AssignmentInConditionSniff, src, want);
}

#[test]
fn php_4_constructors() {
    let src = r"<?php
class A extends B {
    function A() { parent::B(); }
    function __construct() { parent::__construct(); B::B(); }
}
class C { function c() {} }
";
    let want = &[(3, "OldStyleCall"), (4, "OldStyleCall"), (6, "OldStyle")];
    assert_finds(ConstructorNameSniff, src, want);
}

#[test]
fn yoda_conditions() {
    let src = r#"<?php
1 === $a;
$a === 1;
[1] === $a;
["a"] === $a;
(1 + 2) > $a;
foo(1) == $a;
null != $b;
1 + 2 < $a;
"#;
    let want = &[(2, "Found"), (5, "Found"), (6, "Found"), (8, "Found")];
    assert_finds(DisallowYodaConditionsSniff, src, want);
}

#[test]
fn forbidden_functions() {
    let src = r"<?php
sizeof($a);
\sizeof($a);
$a->sizeof();
delete($a);
function sizeof() {}
";
    let want = &[
        (2, "FoundWithAlternative"),
        (3, "FoundWithAlternative"),
        (5, "FoundWithAlternative"),
    ];
    assert_finds(ForbiddenFunctionsSniff::default(), src, want);
}

#[test]
fn deprecated_functions() {
    let src = r"<?php
utf8_encode($a);
$a->utf8_encode($a);
\strftime($a);
";
    let want = &[(2, "Deprecated"), (4, "Deprecated")];
    assert_finds(DeprecatedFunctionsSniff::default(), src, want);
}

#[test]
fn unused_parameters() {
    let src = r#"<?php
function a($a, $b, $c) { return $b; }
function b($a) { return "${a}"; }
function c($a) {}
class A extends B {
    function a($a) { return 1 + 1; }
    function __call($a, $b) { return 1; }
    function __construct(private $a, $b) { $c = 1; }
}
class C implements D { function a($a) { return 1; } function b($a) { return 1 + 1; } }
fn($a, $b) => $a;
"#;
    let want = &[
        (2, "FoundBeforeLastUsed"),
        (2, "FoundAfterLastUsed"),
        (6, "FoundInExtendedClass"),
        (8, "FoundInExtendedClassAfterLastUsed"),
        (10, "FoundInImplementedInterface"),
        (11, "FoundAfterLastUsed"),
    ];
    assert_finds(UnusedFunctionParameterSniff::default(), src, want);
}

#[test]
fn format_of_control_structures() {
    let src = r"<?php
if ($a) {
} else {
}
if($a) {
}
else if ($b){
}
do {
    $a = 1;
} while ($a);
do {
} while($a);
foreach ($a as $b) { // a
}
";
    let want = &[(5, "Found"), (7, "Found"), (7, "Found"), (12, "Found")];
    assert_finds(PearControlSignatureSniff::default(), src, want);
}

#[test]
fn format_of_functions() {
    let src = r"<?php
function a($b) {}
function  b($b) {}
function c ($b) {}
function () {};
abstract class A { abstract  function d(); }
";
    let want = &[(3, "Found"), (4, "Found")];
    assert_finds(SquizFunctionDeclarationSniff::default(), src, want);
}

#[test]
fn required_parameters_behind_optional_ones() {
    let src = r"<?php
function a($a = 1, $b) {}
function b(?A $a = null, $b) {}
fn($a = [], ...$b) => 1;
function ($a = null, $b) {};
";
    let want = &[(2, "NotAtEnd"), (5, "NotAtEnd")];
    assert_finds(ValidDefaultValueSniff, src, want);
}

#[test]
fn doc_comments_of_classes() {
    let src = r"<?php
class A {}
// a
class B {}
/** C */
#[C]
final class C {}
";
    let want = &[
        (2, "Missing"),
        (4, "WrongStyle"),
        (5, "MissingCategoryTag"),
        (5, "MissingPackageTag"),
        (5, "MissingAuthorTag"),
        (5, "MissingLicenseTag"),
        (5, "MissingLinkTag"),
    ];
    assert_finds(PearClassCommentSniff, src, want);
}

#[test]
fn doc_comments_of_files() {
    let src = r"<?php
/**
 * A.
 *
 * @package  a b
 * @category C
 * @category
 * @author   A
 * @author   A B <a.b@example.com>
 * @copyright 2012 2013 A
 * @copyright 2012-2013 A
 * @copyright 2012
 * @license  MIT
 */
$a = 1;
";
    let want = &[
        (5, "CategoryTagOrder"),
        (5, "InvalidPackage"),
        (7, "DuplicateCategoryTag"),
        (7, "EmptyCategoryTag"),
        (8, "PackageTagOrder"),
        (8, "InvalidAuthors"),
        (10, "CopyrightHyphen"),
        (12, "IncompleteCopyright"),
        (13, "IncompleteLicense"),
        (14, "MissingLinkTag"),
    ];
    assert_finds(PearFileCommentSniff, src, want);
}

#[test]
fn assignments_on_two_lines() {
    let src = r"<?php
$a =
    1;
$a
    = 1;
$a
  = 1;
";
    let want = &[(2, "EqualSignLine"), (7, "Indent")];
    assert_finds(MultiLineAssignmentSniff::default(), src, want);
}

#[test]
fn class_names_of_pear() {
    let src = r"<?php
class Foo_Bar {}
class foo_Bar {}
class Foo_bar {}
interface __ {}
";
    let want = &[
        (3, "StartWithCapital"),
        (4, "Invalid"),
        (5, "StartWithCapital"),
        (5, "Invalid"),
    ];
    assert_finds(PearValidClassNameSniff, src, want);
}

#[test]
fn function_names_of_pear() {
    let src = r"<?php
function foo() {}
function Pkg_foo() {}
function pkg_Foo() {}
function _Pkg_foo() {}
function pkg_() {}
function __foo() {}
class A { private function a() {} public function _b() {} function C() {} }
";
    let want = &[
        (4, "FunctionNoCapital"),
        (4, "FunctionNameInvalid"),
        (5, "FunctionUnderscore"),
        (6, "FunctionNoCapital"),
        (6, "FunctionInvalid"),
        (7, "FunctionDoubleUnderscore"),
        (8, "PublicUnderscore"),
        (8, "NotCamelCaps"),
    ];
    assert_finds(PearValidFunctionNameSniff, src, want);
}

#[test]
fn deep_names_in_grouped_imports() {
    let src = r"<?php
use A\{B\C, D\E\F, G};
";
    let want = &[(2, "TooDeep")];
    assert_finds(CompoundNamespaceDepthSniff::default(), src, want);
}

#[test]
fn class_names_of_squiz() {
    let src = r"<?php
class FooBar {}
class Foo_Bar {}
enum foo: string {}
new class {};
";
    let want = &[(3, "NotPascalCase"), (4, "NotPascalCase")];
    assert_finds(SquizValidClassNameSniff, src, want);
}

#[test]
fn heredocs() {
    let src = r"<?php
$a = <<<A
a
A;
$a = <<<'A'
a
A;
";
    let want = &[(2, "HeredocNotAllowed"), (5, "NowdocNotAllowed")];
    assert_finds(HeredocSniff, src, want);
}

#[test]
fn inner_functions() {
    let src = r"<?php
function a() {
    function b() {}
    function () {};
    new class { function c() {} };
}
class A { function d() {
    function e() {}
} }
";
    let want = &[(3, "NotAllowed"), (8, "NotAllowed")];
    assert_finds(InnerFunctionsSniff, src, want);
}

#[test]
fn several_assignments_in_a_statement() {
    let src = r"<?php
$a = $b = 1;
$a['b'] = 1;
if ($a = 1) {}
while ($a = 1) {}
function a($a = 1) {}
foo($a = 1);
A::$a = 1;
class A { public $a = 1; }
$a ? $b = 1 : 2;
$a->b = $a->c = 1;
";
    let want = &[
        (2, "Found"),
        (4, "FoundInControlStructure"),
        (7, "Found"),
        (11, "Found"),
    ];
    assert_finds(DisallowMultipleAssignmentsSniff, src, want);
}

#[test]
fn increments() {
    let src = r"<?php
$i = $i + 1;
$i += 1;
$i += -1;
$i += 2;
$i = $j + 1;
$a = $i++ + 1;
$a = 'a' . $i++;
$a = 'a' . ($i++);
";
    let want = &[
        (2, "Found"),
        (3, "Found"),
        (4, "Found"),
        (7, "NotAllowed"),
        (8, "NoBrackets"),
    ];
    assert_finds(IncrementDecrementUsageSniff, src, want);
}

#[test]
fn loose_and_missing_comparisons() {
    let src = r"<?php
if ($a == 1) {}
if (!$a) {}
if ($a) {}
if ($a === 1 && $b) {}
if (true) {}
$a != 1 ? 1 : 2;
for ($i = 0; $i < 1; $i++) {}
";
    let want = &[
        (2, "NotAllowed"),
        (3, "NotAllowed"),
        (4, "ImplicitTrue"),
        (5, "ImplicitTrue"),
        (7, "NotAllowed"),
    ];
    assert_finds(ComparisonOperatorUsageSniff, src, want);
}

#[test]
fn throws_tags() {
    let src = r"<?php
/** A */
function a() { throw new A(); }
/**
 * @throws A
 */
function b() { throw new A(); throw new B(); }
/**
 * @throws B
 */
function c() { throw new A(); }
/**
 * @throws A
 * @throws B
 */
function d() { try { } catch (A|B $e) { throw $e; } }
";
    let want = &[(2, "Missing"), (6, "WrongNumber"), (10, "Missing")];
    assert_finds(FunctionCommentThrowTagSniff, src, want);
}

#[test]
fn global_keyword() {
    let src = r"<?php
function a() { global $a; }
$a->global();
";
    let want = &[(2, "NotAllowed")];
    assert_finds(GlobalKeywordSniff, src, want);
}

#[test]
fn commented_out_code() {
    let src = r"<?php
// $a = foo($b);

// This is only a text

/*
 * if ($a) { return 1; }
 */
";
    let want = &[(2, "Found"), (6, "Found")];
    assert_finds(CommentedOutCodeSniff::default(), src, want);
}

#[test]
fn property_names_of_pear() {
    let src = r"<?php
class A {
    private $a;
    public $_b;
    var $_c;
    private $_d;
    protected int $e_f;
    private(set) int $_g;
}
$_a = 1;
";
    let want = &[
        (3, "PrivateNoUnderscore"),
        (4, "PublicUnderscore"),
        (8, "PublicUnderscore"),
    ];
    assert_finds(PearValidVariableNameSniff, src, want);
}

#[test]
fn properties_without_a_visibility() {
    let src = r"<?php
class A {
    private $a;
    public $_b;
    var $_c;
    private $_d;
    protected int $e_f;
    private(set) int $_g;
}
$_a = 1;
";
    let want = &[(5, "Missing"), (8, "AsymReadMissing")];
    assert_finds(MemberVarScopeSniff, src, want);
}

#[test]
fn variable_names_of_squiz() {
    let src = r#"<?php
class A {
    private $a;
    public $_b;
    var $_c;
    private $_d;
    protected int $e_f;
    private(set) int $_g;
}
$_a = 1;
$foo_bar = $_SERVER;
$a->foo_bar;
$a->foo_bar();
A::$foo_bar;
"$foo_bar";
"#;
    let want = &[
        (3, "PrivateNoUnderscore"),
        (4, "PublicHasUnderscore"),
        (5, "PublicHasUnderscore"),
        (7, "MemberNotCamelCaps"),
        (8, "PublicHasUnderscore"),
        (10, "NotCamelCaps"),
        (11, "NotCamelCaps"),
        (12, "MemberNotCamelCaps"),
        (14, "MemberNotCamelCaps"),
        (15, "StringNotCamelCaps"),
    ];
    assert_finds(SquizValidVariableNameSniff, src, want);
}

#[test]
fn variable_names_of_zend() {
    let src = r#"<?php
class A {
    private $a;
    public $_b;
    var $_c;
    private $_d;
    protected int $e_f;
    private(set) int $_g;
}
$_a = 1;
$foo_bar = $_SERVER;
$a->foo_bar;
$a->foo_bar();
A::$foo_bar;
"$foo_bar";
"#;
    let want = &[
        (3, "PrivateNoUnderscore"),
        (4, "PublicHasUnderscore"),
        (5, "PublicHasUnderscore"),
        (7, "PrivateNoUnderscore"),
        (7, "MemberVarNotCamelCaps"),
        (8, "PublicHasUnderscore"),
        (10, "NotCamelCaps"),
        (11, "NotCamelCaps"),
        (12, "NotCamelCaps"),
        (14, "NotCamelCaps"),
        (15, "StringVarNotCamelCaps"),
    ];
    assert_finds(ZendValidVariableNameSniff, src, want);
}

#[test]
fn dead_catches() {
    let src = r"<?php
try { } catch (\Throwable $e) { }
catch (A $e) { }
try { } catch (A $e) { } catch (\Throwable $e) { }
";
    let want = &[(3, "CatchAfterThrowableCatch")];
    assert_finds(DeadCatch, src, want);
    let src = r"<?php
namespace A;
use Throwable as T;
try { } catch (B | T $e) { }
catch (A $e) { }
try { } catch (Throwable $e) { } catch (B $e) { }
";
    let want = &[(5, "CatchAfterThrowableCatch")];
    assert_finds(DeadCatch, src, want);
}

#[test]
fn assignments_in_conditions_of_slevomat() {
    let src = r"<?php
if ($a = 1) {}
if ($a == 1) {} elseif ($b = 1) {}
do { $a = 1; } while ($b = 1);
while ($a = 1) {}
";
    let want = &[
        (2, "AssignmentInCondition"),
        (3, "AssignmentInCondition"),
        (4, "AssignmentInCondition"),
    ];
    assert_finds(SlevomatAssignmentInCondition::default(), src, want);
}

#[test]
fn byte_order_marks() {
    let want = &[(1, "Found")];
    assert_finds_in(
        ByteOrderMarkSniff,
        "a.php",
        b"\xef\xbb\xbf<?php\n$a = 1;\n",
        want,
    );
    assert_finds_in(ByteOrderMarkSniff, "a.php", b"<?php\n$a = 1;\n", &[]);
}

#[test]
fn text_before_the_open_tag() {
    let rule = || CharacterBeforePHPOpeningTagSniff;
    assert_finds(rule(), "\n\n<?php\n$a = 1;\n", &[(3, "Found")]);
    assert_finds(rule(), "#!/usr/bin/env php\n<?php\n$a = 1;\n", &[]);
    assert_finds(rule(), "<?php\n$a = 1;\n", &[]);
}

#[test]
fn script_tags() {
    let src = "<?php ?>\n<script language=\"php\"> echo 1; </script>\n<script>a</script>\n";
    assert_eq!(
        messages(DisallowAlternativePHPTagsSniff, "a.php", src),
        [
            "Script style opening tag used; expected \"<?php\" but found \"<script language=\"php\"> echo 1; </script>\n\""
        ]
    );
}

#[test]
fn syntax_errors() {
    let src = "<?php\n\nif (\n";
    let found = found_in(SyntaxSniff, "a.php", src.as_bytes());
    // without php there is nothing to run
    assert!(found.is_empty() || found[0].1 == "PHPSyntax");
    assert_finds(SyntaxSniff, "<?php\n$a = 1;\n", &[]);
}

#[test]
fn file_names() {
    let src = "<?php\nclass FooBar {}\ninterface B {}\n";
    assert_eq!(
        messages(LowercasedFilenameSniff, "src/FooBar.php", src),
        ["Filename \"FooBar.php\" doesn't match the expected filename \"foobar.php\""]
    );
    assert!(messages(LowercasedFilenameSniff, "Src/foo.php", src).is_empty());
    assert_eq!(
        messages(ClassFileNameSniff, "src/FooBar.php", src),
        ["Filename doesn't match interface name; expected file name \"B.php\""]
    );
}

#[test]
fn file_extensions() {
    let class = "<?php\n\nclass A {}\n";
    assert_eq!(
        messages(FileExtensionSniff, "a.php", class),
        ["Class found in \".php\" file; use \".inc\" extension instead"]
    );
    assert!(messages(FileExtensionSniff, "a.inc", class).is_empty());
    assert_eq!(
        messages(FileExtensionSniff, "a.inc", "<?php\n$a = 1;\n"),
        ["No interface or class found in \".inc\" file; use \".php\" extension instead"]
    );
}

#[cfg(unix)]
#[test]
fn executable_files() {
    use std::os::unix::fs::PermissionsExt;

    let path = std::env::temp_dir().join(format!("ecs-rust-{}.php", std::process::id()));
    std::fs::write(&path, "<?php\n").unwrap();
    let mut found = Vec::new();
    for mode in [0o755, 0o644] {
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        found.extend(messages(
            ExecutableFileSniff,
            path.to_str().unwrap(),
            "<?php\n",
        ));
    }
    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        found,
        ["A PHP file should not be executable; found file permissions set to 0755"]
    );
}

#[test]
fn messages_show_what_to_write() {
    let cases = [
        (
            messages(
                PearControlSignatureSniff::default(),
                "a.php",
                "<?php\nif($a){\n}\n",
            ),
            "Expected \"if (...) {\\n\"; found \"if(...){\\n\"",
        ),
        (
            messages(IncrementDecrementUsageSniff, "a.php", "<?php\n$i -= 1;\n"),
            "Decrement operators should be used where possible; found \"$i -= 1;\" but expected \"--$i\"",
        ),
        (
            messages(
                PearValidFunctionNameSniff,
                "a.php",
                "<?php\nfunction Foo_bar_Baz() {}\n",
            ),
            "Function name \"Foo_bar_Baz\" is invalid; consider \"Foo_Bar_baz\" instead",
        ),
        (
            messages(
                CommentedOutCodeSniff::default(),
                "a.php",
                "<?php\n// $a = foo($b);\n",
            ),
            "This comment is 67% valid code; is this commented out code?",
        ),
    ];
    for (found, want) in cases {
        assert_eq!(found, [want]);
    }
}

#[test]
fn yoda_conditions_skip_member_constants() {
    let src = "<?php\nA::NULL === $a;\n$a->null === $b;\n$a?->true === $b;\nnull === $a;\n";
    assert_finds(DisallowYodaConditionsSniff, src, &[(5, "Found")]);
}

#[test]
fn unused_parameters_of_nested_arrow_functions() {
    let src = r#"<?php
$a = fn ($b, $c): \Closure => static fn ($d, $e): string => $b.$c.$d.$e;
$f = fn ($g, $h) => fn ($i): int => $i;
"#;
    let want = &[(3, "FoundAfterLastUsed"), (3, "FoundAfterLastUsed")];
    assert_finds(UnusedFunctionParameterSniff::default(), src, want);
}

#[test]
fn commented_out_code_counts_as_the_tokenizer_does() {
    let src = r#"<?php
// first get(): queueEmptiedAt === null -> parent::get(), sets queueEmptiedAt
$a = 1;
// "Hello" (5 chars) centered in 30-col parent: offset = floor((30-5)/2) = 12
$a = 2;
/*
 * rule: mailbox unknown;
 * sample:
 * ????????????????:
 * xxxxx@yourdomain.com : ????, ?????.
 */
$a = 3;
// $a = $b ? parent: null;
"#;
    assert_finds(CommentedOutCodeSniff::default(), src, &[(13, "Found")]);
}

#[test]
fn line_length_needs_a_php_open_tag() {
    let long = "a".repeat(120);
    let src = format!("<p>{long}</p>\n<?= $a ?>\n");
    assert_finds(LineLengthSniff::default(), &src, &[]);
    let src = format!("<p>{long}</p>\n<?php $a;\n");
    assert_finds(LineLengthSniff::default(), &src, &[(1, "MaxExceeded")]);
}
